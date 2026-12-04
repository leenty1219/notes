---
title: "receive(completion:)"
path: /documentation/combine/record/recording-swift.struct/receive(completion:)
url: https://developer.apple.com/documentation/combine/record/recording-swift.struct/receive(completion:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# receive(completion:)

*Instance Method*

Add a completion to the recording.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
mutating func receive(completion: Subscribers.Completion<Failure>)
```

## Discussion

A `fatalError` will be raised if more than one completion is added.
