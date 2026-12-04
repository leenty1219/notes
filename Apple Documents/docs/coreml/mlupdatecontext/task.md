---
title: "task"
path: /documentation/coreml/mlupdatecontext/task
url: https://developer.apple.com/documentation/coreml/mlupdatecontext/task
kind: property
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+"
---

# task

*Instance Property*

The update task that generated the update context.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+

```swift
var task: MLUpdateTask { get }
```

## See Also

### Getting the update context

- [`event`](event.md) — The event type that triggered an update task to notify your app’s completion and update progress handlers.
- [`MLUpdateProgressEvent`](../mlupdateprogressevent.md) — A type of event during a model update task.
- [`parameters`](parameters.md) — The parameters for the update task.
- [`MLParameterKey`](../mlparameterkey.md) — The keys for the parameter dictionary in a model configuration or a model update context.
