---
title: "resume()"
path: /documentation/coreml/mltask/resume()
url: https://developer.apple.com/documentation/coreml/mltask/resume()
kind: method
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+"
---

# resume()

*Instance Method*

Begins or resumes a machine learning task.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+

```swift
func resume()
```

## Discussion

Use this method to start a task for the first time or resumes a task that has paused. Tasks pause when they notify your app’s progress handlers, such as those you provide to an [`MLUpdateProgressHandlers`](../mlupdateprogresshandlers.md) instance.

## See Also

### Starting and stopping a task

- [`cancel()`](cancel().md) — Cancels a machine learning task before it completes.
