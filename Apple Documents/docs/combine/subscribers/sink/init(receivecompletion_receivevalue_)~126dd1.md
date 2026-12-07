---
title: "init(receiveCompletion:receiveValue:)"
path: /documentation/combine/subscribers/sink/init(receivecompletion:receivevalue:)
url: https://developer.apple.com/documentation/combine/subscribers/sink/init(receivecompletion:receivevalue:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(receiveCompletion:receiveValue:)

*Initializer*

Initializes a sink with the provided closures.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(receiveCompletion: @escaping (Subscribers.Completion<Failure>) -> Void, receiveValue: @escaping (Input) -> Void)
```

## Parameters

- `receiveCompletion`: The closure to execute on completion.
- `receiveValue`: The closure to execute on receipt of a value.
