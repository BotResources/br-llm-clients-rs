use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use br_llm_clients_common_auth::{AccessToken, FormTokenClient, TokenForm, TokenSource};
use br_llm_clients_common_call::{Endpoint, HttpClient, Secret};
use br_llm_clients_common_http::{AuthorizerError, BoxFuture};
use ring::rand::SystemRandom;
use ring::signature::{RSA_PKCS1_SHA256, RsaKeyPair};
use rustls_pki_types::PrivatePkcs8KeyDer;
use rustls_pki_types::pem::PemObject;
use serde_json::{Value, json};

use crate::fail;

const SCOPE: &str = "https://www.googleapis.com/auth/cloud-platform";
const DEFAULT_TOKEN_URI: &str = "https://oauth2.googleapis.com/token";
const LIFETIME_SECONDS: u64 = 3600;

// The token source of the crate is private: the reshaped calls of this example get their
// bearer token the same way (a JWT signed with the key, exchanged at the token URI).
pub struct GoogleKey {
    client_email: String,
    private_key: Secret,
    private_key_id: Option<String>,
    token_uri: String,
    key_pair: RsaKeyPair,
}

impl GoogleKey {
    pub fn from_json(text: &str) -> Result<Self, String> {
        let parsed: Value = serde_json::from_str(text)
            .map_err(|_| "the service account key is not JSON".to_owned())?;
        let member = |name: &str| parsed.get(name).and_then(Value::as_str);
        let client_email = member("client_email")
            .ok_or("the service account key has no client_email")?
            .to_owned();
        let pem = member("private_key").ok_or("the service account key has no private_key")?;
        let der = PrivatePkcs8KeyDer::from_pem_slice(pem.as_bytes())
            .map_err(|_| "the private_key is not a PKCS#8 PEM".to_owned())?;
        let key_pair = RsaKeyPair::from_pkcs8(der.secret_pkcs8_der())
            .map_err(|_| "the private_key is not an RSA key".to_owned())?;
        Ok(Self {
            client_email,
            private_key: Secret::new(pem).map_err(fail)?,
            private_key_id: member("private_key_id")
                .filter(|id| !id.is_empty())
                .map(str::to_owned),
            token_uri: member("token_uri").unwrap_or(DEFAULT_TOKEN_URI).to_owned(),
            key_pair,
        })
    }

    fn assertion(&self) -> Result<Secret, AuthorizerError> {
        let unsignable = |reason: &str| AuthorizerError::unavailable(reason.to_owned());
        let issued = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| unsignable("the clock is before 1970"))?
            .as_secs();
        let mut header = json!({"alg": "RS256", "typ": "JWT"});
        if let (Some(id), Some(members)) = (&self.private_key_id, header.as_object_mut()) {
            members.insert("kid".to_owned(), json!(id));
        }
        let claims = json!({
            "iss": self.client_email,
            "scope": SCOPE,
            "aud": self.token_uri,
            "iat": issued,
            "exp": issued.saturating_add(LIFETIME_SECONDS),
        });
        let encode = |value: &Value| {
            serde_json::to_vec(value)
                .map(|bytes| URL_SAFE_NO_PAD.encode(bytes))
                .map_err(|_| unsignable("a part of the assertion is not JSON"))
        };
        let mut unsigned = encode(&header)?;
        unsigned.push('.');
        unsigned.push_str(&encode(&claims)?);
        let mut signature = vec![0u8; self.key_pair.public().modulus_len()];
        self.key_pair
            .sign(
                &RSA_PKCS1_SHA256,
                &SystemRandom::new(),
                unsigned.as_bytes(),
                &mut signature,
            )
            .map_err(|_| unsignable("the signer refused the key"))?;
        unsigned.push('.');
        unsigned.push_str(&URL_SAFE_NO_PAD.encode(&signature));
        Secret::new(unsigned).map_err(|_| unsignable("the assertion is empty"))
    }
}

pub struct GoogleTokenSource {
    key: Arc<GoogleKey>,
    client: FormTokenClient,
}

impl GoogleTokenSource {
    pub fn new(key: Arc<GoogleKey>, http: HttpClient) -> Result<Self, String> {
        let endpoint = Endpoint::https(&key.token_uri).map_err(fail)?;
        Ok(Self {
            key,
            client: FormTokenClient::new(http, endpoint),
        })
    }
}

impl TokenSource for GoogleTokenSource {
    fn fetch(&self) -> BoxFuture<'_, Result<AccessToken, AuthorizerError>> {
        Box::pin(async move {
            let assertion = self.key.assertion()?;
            let reply = self.client.fetch(&TokenForm::jwt_bearer(assertion)).await?;
            Ok(reply.access_token)
        })
    }

    fn secrets(&self) -> Vec<Secret> {
        vec![self.key.private_key.clone()]
    }
}
