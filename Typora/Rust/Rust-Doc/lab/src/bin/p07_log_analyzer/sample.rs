//! 内置的示例日志(多行字符串字面量)。
//!
//! 格式:`日期 时间 级别 服务名 消息...`,单个空格分隔。
//! 里面故意混了 4 行坏数据:未知级别、坏数字、缺字段、非法日期。

pub const SAMPLE_LOG: &str = "\
# 示例日志:空行和 # 开头的行会被忽略
2026-11-17 08:59:58 INFO gateway server started port=8080
2026-11-17 09:00:01 INFO auth login ok user=alice latency=35ms
2026-11-17 09:00:03 INFO auth login ok user=bob latency=41ms
2026-11-17 09:00:07 WARN auth login failed user=carol reason=bad_password latency=120ms
2026-11-17 09:01:12 INFO orders create order id=1001 latency=210ms
2026-11-17 09:01:15 DEBUG orders cache miss key=cart:1001
2026-11-17 09:02:44 ERROR payment charge failed order=1001 code=502 latency=3012ms
2026-11-17 09:02:45 WARN orders retry payment order=1001 attempt=1
2026-11-17 09:02:51 ERROR payment charge failed order=1001 code=502 latency=2987ms
2026-11-17 09:03:20 INFO orders create order id=1002 latency=185ms
2026-11-17 09:15:02 ERROR gateway upstream timeout path=/api/orders latency=5000ms
2026-11-17 09:15:03 FATAL gateway the sky is falling
2026-11-17 09:20:19 INFO auth login ok user=dave latency=29ms
2026-11-17 09:20:25 INFO auth token refresh user=dave latency=abcms

2026-11-17 09:40:00 INFO
2026-13-40 09:30:00 INFO auth impossible date
2026-11-17 10:05:11 INFO orders create order id=1003 latency=190ms
2026-11-17 10:05:30 ERROR orders db connection lost host=db-1
2026-11-17 10:05:31 ERROR orders db connection lost host=db-1
2026-11-17 10:05:40 INFO orders db reconnected host=db-1 latency=800ms
2026-11-17 10:30:00 WARN gateway slow response path=/api/search latency=1450ms
2026-11-17 11:00:00 INFO payment charge ok order=1003 latency=240ms
2026-11-17 11:00:01 INFO auth login ok user=erin latency=33ms
2026-11-17 11:45:09 ERROR payment charge failed order=1004 code=502 latency=2950ms
2026-11-17 12:00:00 INFO gateway heartbeat
";
