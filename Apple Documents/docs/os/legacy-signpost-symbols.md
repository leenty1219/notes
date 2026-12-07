---
title: "Legacy Signpost Symbols"
path: /documentation/os/legacy-signpost-symbols
url: https://developer.apple.com/documentation/os/legacy-signpost-symbols
kind: collectionGroup
module: os
---

# Legacy Signpost Symbols

*API Collection*

Migrate your code away from using these legacy symbols.

## Topics

### Measure Events

- [`os_signpost(_:dso:log:name:signpostID:)`](os_signpost(__dso_log_name_signpostid_)-2oz8u~758a72.md) — Logs a point of interest in your code as a time interval or as an event for debugging performance in Instruments. *(deprecated)*
- [`os_signpost(_:dso:log:name:signpostID:_:_:)`](os_signpost(__dso_log_name_signpostid_____)-2om9b~1b38f9.md) — Logs a point of interest in your code as a time interval or as an event for debugging performance in Instruments, and includes a detailed message. *(deprecated)*
- [`OSSignpostType`](ossignposttype.md) — The different kinds of signpost. *(deprecated)*
- [`os_signpost(_:dso:log:name:signpostID:)`](os_signpost(__dso_log_name_signpostid_)-12m3v~26eaee.md) — Logs the beginning of an animation as a point-of-interest in your code, without a message. *(deprecated)*
- [`os_signpost(_:dso:log:name:signpostID:_:_:)`](os_signpost(__dso_log_name_signpostid_____)-nez5~e423d4.md) — Logs the beginning of an animation as a point-of-interest in your code, and includes the specified message in the logs. *(deprecated)*
- [`OSSignpostAnimationBegin`](ossignpostanimationbegin.md) — The signpost options to use when measuring animations. *(deprecated)*
- [`AnimationFormatString`](animationformatstring.md) — A namespace for utilities specific to animation-related signposts. *(deprecated)*
- [`os_signpost_id_t`](os_signpost_id_t.md) — An identifier you use to distinguish between signposts that have the same name and destination log.

## See Also

### Measure Events

- [Recording Performance Data](recording-performance-data.md) — Add signposts to record interesting time-based events.
- [`OSSignposter`](ossignposter.md) — An object for measuring task performance using the unified logging system.
- [`OSSignpostType`](ossignposttype.md) — The different kinds of signpost. *(deprecated)*
- [`os_signpost_id_t`](os_signpost_id_t.md) — An identifier you use to distinguish between signposts that have the same name and destination log.
