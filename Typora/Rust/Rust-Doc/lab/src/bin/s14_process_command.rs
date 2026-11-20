//! # s14_process_command：用 std::process::Command 启动子进程
//!
//! 运行：`cargo run -p lab --bin s14_process_command`
//! 需要 unix 环境（`echo`、`sh`、`cat`、`ls` 都是系统自带命令；macOS/Linux 可用）。
//! 观察：
//!   - `output()` 一次性收集 stdout/stderr；`status()` 只关心退出码并继承终端。
//!   - `spawn()` + `Stdio::piped()`：往子进程 stdin 写，再 `wait_with_output()` 读结果。
//!   - 命令不存在 → `io::Error`（NotFound）；命令存在但失败 → `ExitStatus` 非 0。
//!   - `Command::new("echo").arg("a b")` 不经过 shell：没有通配符/管道/引号解析。
//!
//! 试着改改：
//! 1. 把 `.arg("a b; echo hacked")` 理解为一个整体字符串：echo 只会原样打印，这是 `Command` 比 `system()` 安全的原因。
//! 2. 把第 5 节的 `drop(stdin)` 注释掉：`cat` 等不到 EOF，程序永远卡住（死锁经典坑）。试时用 Ctrl-C 结束。
//! 3. 把 `"sh"` 换成 `"definitely-not-a-command"`：得到 `ErrorKind::NotFound`。
//! 4. 在 `child.kill()` 前后各调一次 `try_wait()`，观察 `None` 与 `Some(status)` 的变化。
//! 5. 把 `Stdio::piped()` 换成 `Stdio::inherit()`：子进程输出直接出现在终端，`wait_with_output` 的 stdout 为空。

use std::io::{self, Write};
use std::process::{Command, ExitStatus, Stdio};

fn describe(st: ExitStatus) -> String {
    match st.code() {
        Some(c) => format!("退出码 {c}, success = {}", st.success()),
        None => "被信号终止（unix 上 code() 为 None）".to_string(),
    }
}

fn main() -> io::Result<()> {
    println!("== 1. output()：等它结束并收集 stdout / stderr / status ==");
    let out = Command::new("echo").arg("hello").arg("a b").output()?;
    println!("status  = {}", describe(out.status));
    println!("stdout  = {:?}", String::from_utf8_lossy(&out.stdout)); // 注意：字节，要自己转
    println!("stderr  = {:?}", String::from_utf8_lossy(&out.stderr));

    println!("\n== 2. 参数不经过 shell：不会被拆分、不会展开 ==");
    let out = Command::new("echo").arg("*.rs; echo hacked").output()?;
    print!("stdout  = {}", String::from_utf8_lossy(&out.stdout));

    println!("\n== 3. 想用管道/通配符/重定向？显式调用 sh -c ==");
    let out = Command::new("sh")
        .args(["-c", "echo out; echo err 1>&2; exit 3"])
        .output()?;
    println!("status  = {}", describe(out.status));
    println!(
        "stdout  = {:?}, stderr = {:?}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );

    println!("\n== 4. env / env_clear / current_dir ==");
    let out = Command::new("sh")
        .args(["-c", "echo \"$RL_GREETING from $(basename \"$PWD\")\""])
        .env("RL_GREETING", "你好") // 只对子进程生效，不改本进程环境
        .current_dir("/")
        .output()?;
    print!("stdout  = {}", String::from_utf8_lossy(&out.stdout));
    let out = Command::new("sh")
        .args(["-c", "echo \"[$RL_ONLY]\""])
        .env_clear()
        .env("RL_ONLY", "clean")
        .output()?;
    print!(
        "env_clear 后只剩 RL_ONLY: {}",
        String::from_utf8_lossy(&out.stdout)
    );

    println!("\n== 5. spawn + 管道：给 cat 喂数据 ==");
    let mut child = Command::new("cat")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    {
        let mut stdin = child.stdin.take().expect("stdin 已被 piped"); // take 出来才能 drop
        stdin.write_all("喂给 cat 的内容\n第二行\n".as_bytes())?;
        // stdin 在这里离开作用域被 drop → 关闭管道 → cat 看到 EOF → 退出。不关就死锁。
    }
    let out = child.wait_with_output()?; // 读完 stdout 并 wait
    println!("cat 回显 = {:?}", String::from_utf8_lossy(&out.stdout));
    println!("status   = {}", describe(out.status));

    println!("\n== 6. status()：继承终端 IO，只拿退出状态 ==");
    let st = Command::new("sh").args(["-c", "exit 7"]).status()?;
    println!("{}", describe(st));
    let st = Command::new("true").status()?;
    println!("true => {}", describe(st));
    let st = Command::new("false").status()?;
    println!("false => {}", describe(st));

    println!("\n== 7. spawn / try_wait / kill / wait ==");
    let mut child = Command::new("sleep").arg("30").spawn()?; // 长命令
    println!("pid > 0 ? {}", child.id() > 0);
    println!("刚启动 try_wait = {:?}", child.try_wait()?.is_none()); // 还在跑 → None
    child.kill()?; // unix 上发 SIGKILL
    let st = child.wait()?; // kill 之后必须 wait，回收僵尸进程
    println!("kill 之后 {}", describe(st));

    println!("\n== 8. 命令不存在 vs 命令失败 ==");
    match Command::new("definitely-not-a-command-xyz").output() {
        Ok(_) => println!("意外成功"),
        Err(e) => println!("启动失败: kind = {:?}", e.kind()),
    }
    let out = Command::new("ls").arg("/definitely/not/here").output()?; // 启动成功，但 ls 自己失败
    println!(
        "ls 失败: success = {}, stderr 非空 = {}",
        out.status.success(),
        !out.stderr.is_empty()
    );

    println!("\n== 9. stdout 与 stderr 分开收集 ==");
    let out = Command::new("sh")
        .args(["-c", "echo A; echo B 1>&2"])
        .stderr(Stdio::piped())
        .stdout(Stdio::piped())
        .output()?;
    println!(
        "stdout = {:?}, stderr = {:?}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(())
}
