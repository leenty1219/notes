---
title: "OSSignpostAnimationBegin"
path: /documentation/os/ossignpostanimationbegin
url: https://developer.apple.com/documentation/os/ossignpostanimationbegin
kind: enum
module: os
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+"
---

# OSSignpostAnimationBegin

*Enumeration*

The signpost options to use when measuring animations.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+

```swift
enum OSSignpostAnimationBegin
```

## Topics

### Getting the Animation Options

- [`OSSignpostAnimationBegin.animationBegin`](ossignpostanimationbegin/animationbegin.md) — A signpost that marks the start of an animation.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Measure Events

- [`os_signpost(_:dso:log:name:signpostID:)`](os_signpost(__dso_log_name_signpostid_)-2oz8u~758a72.md) — Logs a point of interest in your code as a time interval or as an event for debugging performance in Instruments. *(deprecated)*
- [`os_signpost(_:dso:log:name:signpostID:_:_:)`](os_signpost(__dso_log_name_signpostid_____)-2om9b~1b38f9.md) — Logs a point of interest in your code as a time interval or as an event for debugging performance in Instruments, and includes a detailed message. *(deprecated)*
- [`OSSignpostType`](ossignposttype.md) — The different kinds of signpost. *(deprecated)*
- [`os_signpost(_:dso:log:name:signpostID:)`](os_signpost(__dso_log_name_signpostid_)-12m3v~26eaee.md) — Logs the beginning of an animation as a point-of-interest in your code, without a message. *(deprecated)*
- [`os_signpost(_:dso:log:name:signpostID:_:_:)`](os_signpost(__dso_log_name_signpostid_____)-nez5~e423d4.md) — Logs the beginning of an animation as a point-of-interest in your code, and includes the specified message in the logs. *(deprecated)*
- [`AnimationFormatString`](animationformatstring.md) — A namespace for utilities specific to animation-related signposts. *(deprecated)*
- [`os_signpost_id_t`](os_signpost_id_t.md) — An identifier you use to distinguish between signposts that have the same name and destination log.
