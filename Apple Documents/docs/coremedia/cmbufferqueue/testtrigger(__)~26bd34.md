---
title: "testTrigger(_:)"
path: /documentation/coremedia/cmbufferqueue/testtrigger(_:)
url: https://developer.apple.com/documentation/coremedia/cmbufferqueue/testtrigger(_:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# testTrigger(_:)

*Instance Method*

Tests a trigger condition.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func testTrigger(_ triggerToken: CMBufferQueue.TriggerToken) -> Bool
```

## See Also

### Managing Triggers

- [`installTrigger(condition:_:)`](installtrigger(condition___)~723faa.md) — Installs a trigger on the queue.
- [`removeTrigger(_:)`](removetrigger(__)~70f806.md) — Removes a trigger from the queue.
- [`CMBufferQueue.TriggerToken`](triggertoken.md) — A type alias for a trigger token.
- [`CMBufferQueue.TriggerCondition`](triggercondition.md) — An enumeration of trigger conditions.
