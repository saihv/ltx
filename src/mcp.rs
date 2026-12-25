//! The same questions, asked by an agent: a Model Context Protocol server on
//! stdin and stdout. Engines stay warm for as long as the session lasts.

use crate::budget::budget;
use crate::report::{Report, Severity};
use crate::studio::{Studio, Variant};
use crate::texlive::canonical;
use anyhow::{bail, Context, Result};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{BufRead, Write};
use std::path::PathBuf;

const PROTOCOLS: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

const GUIDE: &str = "\
Typeset LaTeX and ask about the result instead of reading logs or looking at pages. \
Build first; fix errors from the top, since later ones often follow from the first. \
To change layout, use `try` with several variants at once and apply the one that works: \
it never writes to the project. Use `budget` for page limits. Lengths are PDF points \
from the page's top left.";

pub struct Server {
    warm: usize,
    studios: HashMap<PathBuf, Studio>,
}

#[derive(Deserialize)]
struct Target {
    path: PathBuf,
}

#[derive(Deserialize)]
struct BuildArgs {
    path: PathBuf,
    #[serde(default)]
    finish: bool,
}

#[derive(Deserialize)]
struct PageArgs {
    path: PathBuf,
    page: usize,
}

#[derive(Deserialize)]
struct BudgetArgs {
    path: PathBuf,
    limit: usize,
}

#[derive(Deserialize)]
struct TryArgs {
    path: PathBuf,
    variants: Vec<Variant>,
}

impl Server {
    pub fn new(warm: usize) -> Self {
        Self { warm, studios: HashMap::new() }
    }

    pub fn serve(&mut self, input: impl BufRead, mut output: impl Write) -> Result<()> {
        for line in input.lines() {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }
            let reply = match serde_json::from_str::<Value>(&line) {
                Ok(message) => self.answer(&message),
                Err(e) => Some(failure(Value::Null, -32700, &e.to_string())),
            };
            if let Some(reply) = reply {
                writeln!(output, "{reply}")?;
                output.flush()?;
            }
        }
        Ok(())
    }

    fn answer(&mut self, message: &Value) -> Option<Value> {
        let id = message.get("id")?.clone(); // notifications need no reply
        let params = message.get("params").cloned().unwrap_or(Value::Null);
        let result = match message["method"].as_str().unwrap_or_default() {
            "initialize" => {
                let asked = params["protocolVersion"].as_str().unwrap_or_default();
                let version = PROTOCOLS.iter().find(|v| **v == asked).unwrap_or(&PROTOCOLS[0]);
                json!({
                    "protocolVersion": version,
                    "capabilities": { "tools": {} },
                    "serverInfo": { "name": "ltx", "version": env!("CARGO_PKG_VERSION") },
                    "instructions": GUIDE,
                })
            }
            "ping" => json!({}),
            "tools/list" => json!({ "tools": tools() }),
            "tools/call" => {
                let name = params["name"].as_str().unwrap_or_default();
                let (text, failed) = match self.call(name, params["arguments"].clone()) {
                    Ok(value) => (value.to_string(), false),
                    Err(e) => (format!("{e:#}"), true),
                };
                json!({ "content": [{ "type": "text", "text": text }], "isError": failed })
            }
            other => return Some(failure(id, -32601, &format!("no method {other}"))),
        };
        Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
    }

    fn call(&mut self, tool: &str, args: Value) -> Result<Value> {
        match tool {
            "build" => {
                let BuildArgs { path, finish } = parse(args)?;
                let studio = self.studio(path)?;
                let project = studio.project.clone();
                let proof = if finish { studio.finish()? } else { studio.build()? };
                let pdf = crate::publish(proof, &project)?;
                let answer = summary(&proof.report, &pdf.display().to_string());
                studio.lock()?;
                Ok(answer)
            }
            "outline" => {
                let Target { path } = parse(args)?;
                let report = &self.studio(path)?.build()?.report;
                Ok(json!({ "pages": report.pages, "geometry": report.geometry, "elements": outline(report) }))
            }
            "page" => {
                let PageArgs { path, page } = parse(args)?;
                let report = &self.studio(path)?.build()?.report;
                if page == 0 || page > report.pages {
                    bail!("the document has {} pages", report.pages);
                }
                let lines: Vec<_> = report.lines.iter().filter(|l| l.rect.page == page && !l.text.is_empty()).collect();
                let elements: Vec<_> =
                    report.elements.iter().filter(|e| e.rects.iter().any(|r| r.page == page)).collect();
                Ok(json!({ "page": page, "geometry": report.geometry, "elements": elements, "lines": lines }))
            }
            "budget" => {
                let BudgetArgs { path, limit } = parse(args)?;
                Ok(serde_json::to_value(budget(&self.studio(path)?.build()?.report, limit))?)
            }
            "try" => {
                let TryArgs { path, variants } = parse(args)?;
                Ok(json!({ "trials": self.studio(path)?.attempt(&variants)? }))
            }
            _ => bail!("no tool called {tool}"),
        }
    }

    fn studio(&mut self, path: PathBuf) -> Result<&mut Studio> {
        let key = canonical(&path).with_context(|| format!("cannot find {}", path.display()))?;
        if !self.studios.contains_key(&key) {
            self.studios.insert(key.clone(), Studio::open(&key, self.warm)?);
        }
        Ok(self.studios.get_mut(&key).expect("just inserted"))
    }
}

fn parse<T: DeserializeOwned>(args: Value) -> Result<T> {
    serde_json::from_value(args).context("bad arguments")
}

/// What a build is worth saying first. Notes are counted, not listed.
fn summary(report: &Report, pdf: &str) -> Value {
    let (notes, rest): (Vec<_>, Vec<_>) = report.diagnostics.iter().partition(|d| d.severity == Severity::Note);
    json!({
        "ok": report.ok, "pdf": pdf, "pages": report.pages, "millis": report.millis,
        "diagnostics": rest, "notes": notes.len(),
    })
}

fn outline(report: &Report) -> Vec<Value> {
    report
        .elements
        .iter()
        .filter(|e| !e.kind.starts_with("tabular") && e.kind != "tikzpicture" && !e.rects.is_empty())
        .map(|e| {
            let mut entry =
                json!({ "name": e.name(), "kind": e.kind, "page": e.page(), "at": format!("{}:{}", e.file, e.line) });
            if !e.title.is_empty() && e.kind != "heading" {
                entry["title"] = json!(e.title);
            }
            if !e.labels.is_empty() {
                entry["labels"] = json!(e.labels);
            }
            if e.drift() > 0 {
                entry["pages_after_its_text"] = json!(e.drift());
            }
            entry
        })
        .collect()
}

fn failure(id: Value, code: i32, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

fn tools() -> Value {
    let path = json!({ "type": "string", "description": "The main .tex file, or a directory holding one document." });
    let tool = |name: &str, about: &str, extra: Value, writes: bool| {
        let mut properties = json!({ "path": path });
        let mut required = vec!["path".to_string()];
        for (key, schema) in extra.as_object().into_iter().flatten() {
            properties[key] = schema.clone();
            if schema.get("default").is_none() {
                required.push(key.clone());
            }
        }
        json!({
            "name": name, "description": about,
            "inputSchema": { "type": "object", "properties": properties, "required": required },
            "annotations": { "readOnlyHint": !writes, "openWorldHint": false },
        })
    };
    let edit = json!({
        "type": "object", "required": ["old", "new"],
        "properties": {
            "file": { "type": "string", "description": "Relative to the project. Defaults to the main file." },
            "old": { "type": "string", "description": "Text to replace. Must occur exactly once." },
            "new": { "type": "string" },
        },
    });
    let variant = json!({
        "type": "object", "required": ["name", "edits"],
        "properties": { "name": { "type": "string" }, "edits": { "type": "array", "items": edit } },
    });
    json!([
        tool("build", "Typeset the document and write its PDF. Returns errors and layout problems, each with its place in the source, the macros involved and a suggested fix. Quick by default; set finish when the work is done, for the PDF to submit or share.", json!({ "finish": { "type": "boolean", "default": false } }), true),
        tool("outline", "List headings, floats, equations and theorems with their page, source line and labels, and say which floats drifted from their text.", json!({}), false),
        tool("page", "Read one typeset page: every line of text and every element, with its rectangle and source line.", json!({ "page": { "type": "integer", "minimum": 1 } }), false),
        tool("budget", "Measure the body against a page limit, bibliography excluded. Returns how many lines over it is, and which paragraphs would each give back a line for a few words.", json!({ "limit": { "type": "integer", "minimum": 1 } }), false),
        tool("try", "Typeset several alternative edits in parallel without changing any file. For each: pages, body lines gained or saved, problems fixed or introduced, and elements that moved.", json!({ "variants": { "type": "array", "items": variant, "minItems": 1 } }), false),
    ])
}
