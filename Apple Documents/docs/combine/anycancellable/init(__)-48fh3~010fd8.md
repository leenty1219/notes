---
title: "init(_:)"
path: /documentation/combine/anycancellable/init(_:)-48fh3
url: https://developer.apple.com/documentation/combine/anycancellable/init(_:)-48fh3
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(_:)

*Initializer*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init<C>(_ canceller: C) where C : Cancellable
```

## See Also

### Creating a type-erased cancellable

- [`init(_:)`](init(__)-3icn3~e5cd6a.md) — Initializes the cancellable object with the given cancel-time closure.
