---
title: "init(recording:)"
path: /documentation/combine/record/init(recording:)
url: https://developer.apple.com/documentation/combine/record/init(recording:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(recording:)

*Initializer*

Creates a record publisher from an existing recording.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(recording: Record<Output, Failure>.Recording)
```

## Parameters

- `recording`: A previously-recorded recording of published elements and a completion.

## See Also

### Creating a record publisher

- [`init(output:completion:)`](init(output_completion_)~6f2863.md) — Creates a record publisher to publish the provided elements, followed by the provided completion value.
- [`init(record:)`](init(record_)~556813.md) — Creates a publisher to interactively record a series of outputs and a completion.
