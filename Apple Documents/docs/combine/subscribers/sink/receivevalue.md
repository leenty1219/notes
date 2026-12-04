---
title: "receiveValue"
path: /documentation/combine/subscribers/sink/receivevalue
url: https://developer.apple.com/documentation/combine/subscribers/sink/receivevalue
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# receiveValue

*Instance Property*

The closure to execute on receipt of a value.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
final var receiveValue: (Input) -> Void { get }
```

## See Also

### Inspecting subscriber properties

- [`receiveCompletion`](receivecompletion.md) — The closure to execute on completion.
