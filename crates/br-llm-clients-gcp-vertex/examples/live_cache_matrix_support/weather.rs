use br_llm_clients_core::{Parameter, ParameterKind, Parameters, ToolSpec};
use br_llm_messages::{BlockId, ModelResponse, RuntimeToolCall, RuntimeToolResult, ToolName};
use serde_json::Value;

use crate::fail;
use crate::thread::plain_text;

pub fn weather_tool() -> Result<ToolSpec, String> {
    let name = ToolName::new("get_weather").map_err(fail)?;
    let city = Parameter::new("city", "The name of the city", true, ParameterKind::String)
        .map_err(fail)?;
    let parameters = Parameters::new(vec![city]).map_err(fail)?;
    ToolSpec::new(name, "Gives the current weather of a city", parameters).map_err(fail)
}

/// A fixed weather report for every tool call of `response`.
pub fn results_of(response: &ModelResponse) -> Result<Vec<RuntimeToolResult>, String> {
    response.runtime_calls().map(fake_weather).collect()
}

fn fake_weather(call: &RuntimeToolCall) -> Result<RuntimeToolResult, String> {
    let arguments = call.arguments().deserialize_into::<Value>().map_err(fail)?;
    let city = arguments
        .get("city")
        .and_then(Value::as_str)
        .unwrap_or("an unknown city");
    let report = format!("{city}: 18 degrees Celsius, partly cloudy");
    RuntimeToolResult::new(
        BlockId::mint(),
        call.id(),
        call.name().clone(),
        false,
        vec![plain_text(&report)?],
    )
    .map_err(fail)
}
