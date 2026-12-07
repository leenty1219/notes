---
title: "os_signpost(_:dso:log:name:signpostID:)"
path: /documentation/os/os_signpost(_:dso:log:name:signpostid:)-12m3v
url: https://developer.apple.com/documentation/os/os_signpost(_:dso:log:name:signpostid:)-12m3v
kind: func
module: os
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+"
---

# os_signpost(_:dso:log:name:signpostID:)

*Function*

Logs the beginning of an animation as a point-of-interest in your code, without a message.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+

```swift
func os_signpost(_ animationBegin: OSSignpostAnimationBegin, dso: UnsafeRawPointer = #dsohandle, log: OSLog, name: StaticString, signpostID: OSSignpostID = .exclusive)
```

## Parameters

- `animationBegin`: The type of animation signpost to create.
- `log`: The log object to write the signpost to.
- `name`: The name of the signpost.
- `signpostID`: A signpost identifier you use to disambiguate between signposts with the same name. If you specify [`invalid`](ossignpostid/invalid.md) or [`null`](ossignpostid/null.md) for this parameter, this method does nothing.

## See Also

### Measure Events

- [`os_signpost(_:dso:log:name:signpostID:)`](os_signpost(__dso_log_name_signpostid_)-2oz8u~758a72.md) — Logs a point of interest in your code as a time interval or as an event for debugging performance in Instruments. *(deprecated)*
- [`os_signpost(_:dso:log:name:signpostID:_:_:)`](os_signpost(__dso_log_name_signpostid_____)-2om9b~1b38f9.md) — Logs a point of interest in your code as a time interval or as an event for debugging performance in Instruments, and includes a detailed message. *(deprecated)*
- [`OSSignpostType`](ossignposttype.md) — The different kinds of signpost. *(deprecated)*
- [`os_signpost(_:dso:log:name:signpostID:_:_:)`](os_signpost(__dso_log_name_signpostid_____)-nez5~e423d4.md) — Logs the beginning of an animation as a point-of-interest in your code, and includes the specified message in the logs. *(deprecated)*
- [`OSSignpostAnimationBegin`](ossignpostanimationbegin.md) — The signpost options to use when measuring animations. *(deprecated)*
- [`AnimationFormatString`](animationformatstring.md) — A namespace for utilities specific to animation-related signposts. *(deprecated)*
- [`os_signpost_id_t`](os_signpost_id_t.md) — An identifier you use to distinguish between signposts that have the same name and destination log.
