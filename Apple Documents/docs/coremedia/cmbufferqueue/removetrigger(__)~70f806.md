---
title: "removeTrigger(_:)"
path: /documentation/coremedia/cmbufferqueue/removetrigger(_:)
url: https://developer.apple.com/documentation/coremedia/cmbufferqueue/removetrigger(_:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# removeTrigger(_:)

*Instance Method*

Removes a trigger from the queue.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func removeTrigger(_ triggerToken: CMBufferQueue.TriggerToken) throws
```

## See Also

### Managing Triggers

- [`installTrigger(condition:_:)`](installtrigger(condition___)~723faa.md) — Installs a trigger on the queue.
- [`testTrigger(_:)`](testtrigger(__)~26bd34.md) — Tests a trigger condition.
- [`CMBufferQueue.TriggerToken`](triggertoken.md) — A type alias for a trigger token.
- [`CMBufferQueue.TriggerCondition`](triggercondition.md) — An enumeration of trigger conditions.
