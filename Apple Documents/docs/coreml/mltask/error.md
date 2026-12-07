---
title: "error"
path: /documentation/coreml/mltask/error
url: https://developer.apple.com/documentation/coreml/mltask/error
kind: property
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+"
---

# error

*Instance Property*

The underlying error if the task is in a failed state.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+

```swift
var error: (any Error)? { get }
```

## See Also

### Checking the state of a task

- [`state`](state.md) — The current state of the machine learning task.
- [`MLTaskState`](../mltaskstate.md) — The state of a machine learning task.
