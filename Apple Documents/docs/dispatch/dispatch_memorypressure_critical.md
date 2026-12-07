---
title: "DISPATCH_MEMORYPRESSURE_CRITICAL"
path: /documentation/dispatch/dispatch_memorypressure_critical
url: https://developer.apple.com/documentation/dispatch/dispatch_memorypressure_critical
kind: var
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DISPATCH_MEMORYPRESSURE_CRITICAL

*Global Variable*

The system memory pressure condition is at the critical stage.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var DISPATCH_MEMORYPRESSURE_CRITICAL: Int32 { get }
```

## Discussion

Apps should release as much memory as possible.

## See Also

### Memory Pressure Event Flags

- [`DISPATCH_MEMORYPRESSURE_WARN`](dispatch_memorypressure_warn.md) — The system memory pressure condition is at the warning stage.
- [`DISPATCH_MEMORYPRESSURE_NORMAL`](dispatch_memorypressure_normal.md) — The system memory pressure condition has returned to normal.
