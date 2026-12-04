---
title: "init(output:completion:)"
path: /documentation/combine/record/recording-swift.struct/init(output:completion:)
url: https://developer.apple.com/documentation/combine/record/recording-swift.struct/init(output:completion:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(output:completion:)

*Initializer*

Set up a complete recording with the specified output and completion.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(output: [Output], completion: Subscribers.Completion<Failure> = .finished)
```

## See Also

### Creating a recording

- [`init()`](init().md) — Set up a recording in a state ready to receive output.
