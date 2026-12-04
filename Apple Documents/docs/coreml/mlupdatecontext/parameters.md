---
title: "parameters"
path: /documentation/coreml/mlupdatecontext/parameters
url: https://developer.apple.com/documentation/coreml/mlupdatecontext/parameters
kind: property
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+"
---

# parameters

*Instance Property*

The parameters for the update task.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+

```swift
var parameters: [MLParameterKey : Any] { get }
```

## See Also

### Getting the update context

- [`event`](event.md) — The event type that triggered an update task to notify your app’s completion and update progress handlers.
- [`MLUpdateProgressEvent`](../mlupdateprogressevent.md) — A type of event during a model update task.
- [`task`](task.md) — The update task that generated the update context.
- [`MLParameterKey`](../mlparameterkey.md) — The keys for the parameter dictionary in a model configuration or a model update context.
