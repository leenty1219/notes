---
title: "init(_:)"
path: /documentation/observation/observations/init(_:)
url: https://developer.apple.com/documentation/observation/observations/init(_:)
kind: init
module: Observation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(_:)

*Initializer*

Constructs an asynchronous sequence for a given closure by tracking changes of `@Observable` types.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init(_ emit: @escaping @isolated(any) @Sendable () throws(Failure) -> Element)
```

## Parameters

- `emit`: A closure to generate an element for the sequence.

## Discussion

The emit closure is responsible for extracting a value out of a single or many `@Observable` types.
