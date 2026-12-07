---
title: "SignpostMetadata"
path: /documentation/os/signpostmetadata
url: https://developer.apple.com/documentation/os/signpostmetadata
kind: typealias
module: os
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# SignpostMetadata

*Type Alias*

The type that represents a message you attach to a signpost.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
typealias SignpostMetadata = OSLogMessage
```

## See Also

### Starting a Signposted Interval

- [`beginInterval(_:id:)`](ossignposter/begininterval(__id_)~dbfa27.md) — Begins a signposted interval.
- [`beginInterval(_:id:_:)`](ossignposter/begininterval(__id___)~73cacc.md) — Begins a signposted interval and attaches the specified message.
- [`beginAnimationInterval(_:id:)`](ossignposter/beginanimationinterval(__id_)~5fc7d4.md) — Begins a signposted interval for measuring an animation.
- [`beginAnimationInterval(_:id:_:)`](ossignposter/beginanimationinterval(__id___)~ccb163.md) — Begins a signposted interval for measuring an animation, and attaches a message.
- [`OSSignpostIntervalState`](ossignpostintervalstate.md) — An object that tracks the state of a signposted interval.
