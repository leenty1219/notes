//! # c21_http_parse：把 HTTP 请求/响应当成"纯文本协议"来解析（官方 21-01 "Looking More Closely at an HTTP Request"）
//!
//! 运行：`cargo run -p lab --bin c21_http_parse`
//! 观察：一个请求 = 请求行 + 若干头 + 空行 + 可选正文；换行是 `\r\n`；
//!       响应的 Content-Length 必须按"字节数"计算（中文一个字 3 字节）。
//!
//! 试着改改：
//! 1. 把 RAW 里的某个 `\r\n` 改成 `\n`，观察 `lines()`（兼容两种）与 `split("\r\n")`（只认 CRLF）的差异。
//! 2. 把 `content_length` 改成 `body.chars().count()`，观察中文正文长度对不上。
//! 3. 把 `parse_request` 的返回类型里 `&'a str` 改成 `String`，思考借用与拷贝的取舍（无编译错误，纯设计练习）。
//! 4. 删掉 `parse_request` 返回类型里的生命周期 `<'a>`：编译错误 E0106（missing lifetime specifier）。

use std::collections::BTreeMap;

const RAW: &str = "GET /sleep?ms=200 HTTP/1.1\r\nHost: localhost:7878\r\nUser-Agent: demo/1.0\r\nAccept: */*\r\n\r\n";

#[derive(Debug)]
struct Request<'a> {
    method: &'a str,
    path: &'a str,
    version: &'a str,
    headers: BTreeMap<&'a str, &'a str>,
}

fn parse_request<'a>(raw: &'a str) -> Option<Request<'a>> {
    let (head, _body) = raw.split_once("\r\n\r\n")?; // 空行把头和正文隔开
    let mut lines = head.split("\r\n");
    let mut first = lines.next()?.split(' ');
    let (method, path, version) = (first.next()?, first.next()?, first.next()?);
    let headers = lines.filter_map(|l| l.split_once(": ")).collect();
    Some(Request {
        method,
        path,
        version,
        headers,
    })
}

fn build_response(status: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\n\r\n{body}",
        body.len() // len() 是字节数，正是 HTTP 要的
    )
}

fn main() {
    println!("[步骤 1] 原始请求（\\r\\n 用转义显示）：\n{:?}\n", RAW);
    let req = parse_request(RAW).expect("格式正确");
    println!("[步骤 2] 解析结果：\n{req:#?}\n");
    println!("[步骤 3] 路径里的查询串：{:?}", req.path.split_once('?'));
    println!(
        "        协议版本 = {}，Host 头 = {:?}",
        req.version,
        req.headers.get("Host")
    );

    let body = "你好";
    println!(
        "\n[步骤 4] 字符数 = {}，字节数 = {}",
        body.chars().count(),
        body.len()
    );
    println!("[步骤 5] 响应：\n{:?}", build_response("200 OK", body));

    println!(
        "\n[步骤 6] 不合法请求：{:?}",
        parse_request("GET /\r\n\r\n").map(|r| r.method)
    );
}
