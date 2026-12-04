---
title: "init(output:completion:)"
path: /documentation/combine/record/init(output:completion:)
url: https://developer.apple.com/documentation/combine/record/init(output:completion:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(output:completion:)

*Initializer*

Creates a record publisher to publish the provided elements, followed by the provided completion value.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(output: [Output], completion: Subscribers.Completion<Failure>)
```

## Parameters

- `output`: An array of output elements to publish.
- `completion`: The completion value with which to end publishing.

## See Also

### Creating a record publisher

- [`init(record:)`](init(record_)~556813.md) — Creates a publisher to interactively record a series of outputs and a completion.
- [`init(recording:)`](init(recording_)~e76988.md) — Creates a record publisher from an existing recording.
