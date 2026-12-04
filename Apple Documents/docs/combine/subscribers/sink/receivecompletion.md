---
title: "receiveCompletion"
path: /documentation/combine/subscribers/sink/receivecompletion
url: https://developer.apple.com/documentation/combine/subscribers/sink/receivecompletion
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# receiveCompletion

*Instance Property*

The closure to execute on completion.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
final var receiveCompletion: (Subscribers.Completion<Failure>) -> Void { get }
```

## See Also

### Inspecting subscriber properties

- [`receiveValue`](receivevalue.md) — The closure to execute on receipt of a value.
