---
title: "os_signpost(_:dso:log:name:signpostID:)"
path: /documentation/os/os_signpost(_:dso:log:name:signpostid:)-2oz8u
url: https://developer.apple.com/documentation/os/os_signpost(_:dso:log:name:signpostid:)-2oz8u
kind: func
module: os
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS, watchOS 5.0+"
---

# os_signpost(_:dso:log:name:signpostID:)

*Function*

Logs a point of interest in your code as a time interval or as an event for debugging performance in Instruments.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS, watchOS 5.0+

```swift
func os_signpost(_ type: OSSignpostType, dso: UnsafeRawPointer = #dsohandle, log: OSLog, name: StaticString, signpostID: OSSignpostID = .exclusive)
```

## Parameters

- `type`: The type of signpost to create.
- `log`: A log object to write the signpost to.
- `name`: The name of the signpost.
- `signpostID`: A signpost identifier you use to disambiguate between signposts with the same name.

## See Also

### Measure Events

- [`os_signpost(_:dso:log:name:signpostID:_:_:)`](os_signpost(__dso_log_name_signpostid_____)-2om9b~1b38f9.md) — Logs a point of interest in your code as a time interval or as an event for debugging performance in Instruments, and includes a detailed message. *(deprecated)*
- [`OSSignpostType`](ossignposttype.md) — The different kinds of signpost. *(deprecated)*
- [`os_signpost(_:dso:log:name:signpostID:)`](os_signpost(__dso_log_name_signpostid_)-12m3v~26eaee.md) — Logs the beginning of an animation as a point-of-interest in your code, without a message. *(deprecated)*
- [`os_signpost(_:dso:log:name:signpostID:_:_:)`](os_signpost(__dso_log_name_signpostid_____)-nez5~e423d4.md) — Logs the beginning of an animation as a point-of-interest in your code, and includes the specified message in the logs. *(deprecated)*
- [`OSSignpostAnimationBegin`](ossignpostanimationbegin.md) — The signpost options to use when measuring animations. *(deprecated)*
- [`AnimationFormatString`](animationformatstring.md) — A namespace for utilities specific to animation-related signposts. *(deprecated)*
- [`os_signpost_id_t`](os_signpost_id_t.md) — An identifier you use to distinguish between signposts that have the same name and destination log.
