---
title: "installTrigger(condition:_:)"
path: /documentation/coremedia/cmbufferqueue/installtrigger(condition:_:)
url: https://developer.apple.com/documentation/coremedia/cmbufferqueue/installtrigger(condition:_:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# installTrigger(condition:_:)

*Instance Method*

Installs a trigger on the queue.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func installTrigger(condition: CMBufferQueue.TriggerCondition, _ body: CMBufferQueueTriggerHandler? = nil) throws -> CMBufferQueue.TriggerToken
```

## See Also

### Managing Triggers

- [`removeTrigger(_:)`](removetrigger(__)~70f806.md) — Removes a trigger from the queue.
- [`testTrigger(_:)`](testtrigger(__)~26bd34.md) — Tests a trigger condition.
- [`CMBufferQueue.TriggerToken`](triggertoken.md) — A type alias for a trigger token.
- [`CMBufferQueue.TriggerCondition`](triggercondition.md) — An enumeration of trigger conditions.
