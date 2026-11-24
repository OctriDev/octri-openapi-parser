//! Node-API owns scheduling and strings; parser behavior stays in octri-parser.
use napi::{Task, bindgen_prelude::*};
use napi_derive::napi;
use octri_parser::wire;

/// Runs one parser call on the libuv thread pool.
pub struct ParserTask(Option<Box<dyn FnOnce() -> String + Send>>);

impl Task for ParserTask {
    type Output = String;
    type JsValue = String;
    fn compute(&mut self) -> napi::Result<String> {
        self.0
            .take()
            .map(|call| call())
            .ok_or_else(|| napi::Error::from_reason("Parser task already ran"))
    }
    fn resolve(&mut self, _: Env, output: String) -> napi::Result<String> {
        Ok(output)
    }
}

fn task(call: impl FnOnce() -> String + Send + 'static) -> AsyncTask<ParserTask> {
    AsyncTask::new(ParserTask(Some(Box::new(call))))
}

#[napi]
pub fn execute(request: String) -> AsyncTask<ParserTask> {
    task(move || {
        wire::encode_report(wire::request(&request).and_then(octri_parser_native::execute))
    })
}

#[napi(js_name = "executeDocument")]
pub fn execute_document(request: String) -> AsyncTask<ParserTask> {
    task(move || {
        wire::encode_document(
            wire::request(&request).and_then(octri_parser_native::execute_document),
        )
    })
}

#[napi(js_name = "serializeDocument")]
pub fn serialize_document(
    document: String,
    format: String,
    limits: String,
) -> AsyncTask<ParserTask> {
    task(move || wire::serialize_document(&document, &format, &limits))
}
