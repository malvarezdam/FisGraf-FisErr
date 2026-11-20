//! Pruebas de `fisgraf-cli` ejecutando el programa real.

use std::path::PathBuf;
use std::process::Command;

use serde_json::Value;

fn cli(args: &[&str], stdin: Option<&str>) -> (bool, Value) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_fisgraf-cli"));
    cmd.args(args);
    let out = if let Some(input) = stdin {
        use std::io::Write;
        let mut child = cmd.stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
        child.wait_with_output().unwrap()
    } else {
        cmd.output().unwrap()
    };
    let text = String::from_utf8(out.stdout).unwrap();
    (out.status.success(), serde_json::from_str(&text).unwrap_or_else(|e| panic!("{e}: {text}")))
}

fn temp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("fisgraf_cli_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d.join(name)
}

#[test]
fn errores_from_stdin() {
    let input = r#"{
        "nombre": "g", "unidad": "m/s^2", "ecuacion": "4*pi^2*L/T^2",
        "variables": { "L": [1.0, 0.001], "T": { "valor": 2.007, "sigma": 0.005 } },
        "metodo": "monte_carlo", "muestras": 20000
    }"#;
    let (ok, v) = cli(&["errores", "-"], Some(input));
    assert!(ok, "{v}");
    assert_eq!(v["resultado"], "g = 9,80 ± 0,05 m/s^2");
    assert_eq!(v["metodo"], "monte_carlo");
    assert_eq!(v["metodos"].as_array().unwrap().len(), 5);
    assert_eq!(v["derivadas"]["T"], "-8*pi^2*L/T^3");
    assert!(v["funcion_error"].as_str().unwrap().starts_with("sqrt("));
    assert!(v["presupuesto"][1]["aporte_pct"].as_f64().unwrap() > 95.0);
}

#[test]
fn errores_with_constants_and_bad_input() {
    let input = r#"{ "ecuacion": "k*x", "variables": { "x": [2, 0.1] }, "constantes": { "k": 3 }, "coma_decimal": false }"#;
    let (ok, v) = cli(&["errores", "-"], Some(input));
    assert!(ok);
    assert_eq!(v["resultado"], "f = 6.00 ± 0.30");

    let (ok, v) = cli(&["errores", "-"], Some(r#"{ "ecuacion": "x*y", "variables": { "x": [1, 0.1] } }"#));
    assert!(!ok);
    assert!(v["error"].as_str().unwrap().contains("nombres sin definir: y"), "{v}");
    let (ok, v) = cli(&["errores", "-"], Some(r#"{ "ecuacion": "x", "variabels": {} }"#));
    assert!(!ok);
    assert!(v["error"].as_str().unwrap().contains("variabels"), "{v}");
}

#[test]
fn ajustar_inline_and_csv() {
    let input = r#"{
        "datos": { "x": [1, 2, 3, 4, 5], "y": [2.1, 3.9, 6.2, 7.8, 10.1], "sy": [0.2, 0.2, 0.2, 0.2, 0.2] },
        "modelo": "a*x + b", "parametros": { "a": 1, "b": 0 }, "covarianza": "absoluta"
    }"#;
    let (ok, v) = cli(&["ajustar", "-"], Some(input));
    assert!(ok, "{v}");
    assert_eq!(v["metodo"], "lineal");
    assert!((v["parametros"][0]["valor"].as_f64().unwrap() - 1.99).abs() < 0.01);
    assert!(v["estadisticos"]["r2"].as_f64().unwrap() > 0.99);
    assert_eq!(v["estadisticos"]["gl"], 3);

    let csv = temp("datos.csv");
    std::fs::write(&csv, "t;y;sy\n0,1;0,05;0,01\n0,2;0,20;0,01\n0,3;0,44;0,01\n0,4;0,79;0,01\n0,5;1,22;0,01\n").unwrap();
    let spec = temp("ajuste.json");
    std::fs::write(
        &spec,
        r#"{ "archivo": "datos.csv", "x": "A2:A", "y": "B2:B", "sy": "C2:C",
             "modelo": "0.5*g*t^2", "variable": "t",
             "parametros": { "g": { "inicial": 9, "min": 0, "unidad": "m/s^2" } } }"#,
    )
    .unwrap();
    let (ok, v) = cli(&["ajustar", spec.to_str().unwrap()], None);
    assert!(ok, "{v}");
    assert!(v["parametros"][0]["texto"].as_str().unwrap().starts_with("g = 9,7"), "{v}");
}

#[test]
fn grafico_from_project() {
    let project = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../graficos/datos_de_prueba/proyectos/01_caida_libre.fisgraf.json");
    let out = temp("salida");
    let (ok, v) = cli(&["grafico", project.to_str().unwrap(), "--salida", out.to_str().unwrap(), "--formatos", "tex,tikz"], None);
    assert!(ok, "{v}");
    let files = v["archivos"].as_array().unwrap();
    assert_eq!(files.len(), 2);
    assert!(out.join("01_caida_libre.tex").is_file());
    assert_eq!(v["ajustes"][0]["convergio"], true);
    assert!(v["ajustes"][0]["r2"].as_f64().unwrap() > 0.999);
}

#[test]
fn templates_are_valid_input() {
    for cmd in ["errores", "ajustar"] {
        let (ok, template) = cli(&["plantilla", cmd], None);
        assert!(ok);
        let (ok, v) = cli(&[cmd, "-"], Some(&template.to_string()));
        assert!(ok, "{cmd}: {v}");
    }
    let (ok, t) = cli(&["plantilla", "grafico"], None);
    assert!(ok);
    let p: fisgraf::config::ProjectConfig = serde_json::from_value(t).unwrap();
    assert_eq!(p.fits[0].model.parameters.len(), 2);
}

/// Con una ruta relativa, el PNG debe quedar junto al proyecto (antes quedaba
/// en la carpeta temporal de compilación).
#[test]
fn grafico_with_relative_paths() {
    if fisgraf::render::compile::find_program("lualatex").is_none() {
        return;
    }
    let dir = std::env::temp_dir().join(format!("fisgraf_cli_rel_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("d.csv"), "x;y\n1;2,0\n2;4,1\n3;5,9\n").unwrap();
    std::fs::write(
        dir.join("p.fisgraf.json"),
        r#"{ "excel_path": "d.csv", "series": [ { "id": 1, "x_range": "A2:A", "y_range": "B2:B" } ], "export": { "file_stem": "g", "pdf": false, "png": true, "png_dpi": 80 } }"#,
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_fisgraf-cli")).args(["grafico", "p.fisgraf.json"]).current_dir(&dir).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stdout));
    assert!(dir.join("g.png").is_file());
    std::fs::remove_dir_all(dir).unwrap();
}

/// Conversación MCP completa por stdio, como la haría una aplicación de IA.
#[test]
fn mcp_server_session() {
    use std::io::Write;
    let dir = std::env::temp_dir().join(format!("fisgraf_mcp_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("d.csv"), "x;y\n1;2,0\n2;4,1\n3;5,9\n4;8,1\n").unwrap();
    let carpeta = dir.to_str().unwrap();
    let messages = [
        serde_json::json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-03-26", "capabilities": {}, "clientInfo": { "name": "prueba", "version": "1" } } }),
        serde_json::json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
        serde_json::json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }),
        serde_json::json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": { "name": "propagar_errores", "arguments": {
            "nombre": "g", "unidad": "m/s^2", "ecuacion": "4*pi^2*L/T^2", "variables": { "L": [1.0, 0.001], "T": [2.007, 0.005] } } } }),
        serde_json::json!({ "jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": { "name": "ajustar_modelo", "arguments": {
            "datos": { "x": [1, 2, 3, 4], "y": [2.0, 4.1, 5.9, 8.1] }, "modelo": "a*x + b", "parametros": { "a": 1, "b": 0 } } } }),
        serde_json::json!({ "jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": { "name": "propagar_errores", "arguments": { "ecuacion": "a*" } } }),
        serde_json::json!({ "jsonrpc": "2.0", "id": 6, "method": "tools/call", "params": { "name": "generar_grafico", "arguments": {
            "carpeta": carpeta, "formatos": ["tex"],
            "proyecto_json": { "excel_path": "d.csv", "series": [ { "id": 1, "x_range": "A2:A", "y_range": "B2:B" } ], "export": { "file_stem": "g" } } } } }),
        serde_json::json!({ "jsonrpc": "2.0", "id": 7, "method": "no/existe" }),
    ];
    let mut child = Command::new(env!("CARGO_BIN_EXE_fisgraf-cli"))
        .arg("mcp")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    {
        let mut stdin = child.stdin.take().unwrap();
        for m in &messages {
            writeln!(stdin, "{m}").unwrap();
        }
    }
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let replies: Vec<Value> = String::from_utf8(out.stdout).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    // La notificación no tiene respuesta: 7 respuestas para 8 mensajes, en orden.
    assert_eq!(replies.iter().map(|r| r["id"].as_i64().unwrap()).collect::<Vec<_>>(), [1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(replies[0]["result"]["protocolVersion"], "2025-03-26");
    assert_eq!(replies[0]["result"]["serverInfo"]["name"], "fisgraf");
    let names: Vec<&str> = replies[1]["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["propagar_errores", "ajustar_modelo", "generar_grafico", "plantilla", "referencia_proyecto"]);
    let payload = |i: usize| -> Value { serde_json::from_str(replies[i]["result"]["content"][0]["text"].as_str().unwrap()).unwrap() };
    assert_eq!(replies[2]["result"]["isError"], false);
    assert_eq!(payload(2)["resultado"], "g = 9,80 ± 0,05 m/s^2");
    assert!(payload(3)["estadisticos"]["r2"].as_f64().unwrap() > 0.99);
    assert_eq!(replies[4]["result"]["isError"], true);
    assert!(payload(4)["error"].as_str().unwrap().len() > 5);
    assert_eq!(replies[5]["result"]["isError"], false, "{}", replies[5]);
    assert!(dir.join("g.fisgraf.json").is_file() && dir.join("g.tex").is_file());
    assert_eq!(replies[6]["error"]["code"], -32601);
    std::fs::remove_dir_all(dir).unwrap();
}
