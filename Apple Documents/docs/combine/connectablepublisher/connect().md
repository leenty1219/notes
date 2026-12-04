---
title: "connect()"
path: /documentation/combine/connectablepublisher/connect()
url: https://developer.apple.com/documentation/combine/connectablepublisher/connect()
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# connect()

*Instance Method*

Connects to the publisher, allowing it to produce elements, and returns an instance with which to cancel publishing.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func connect() -> any Cancellable
```

## Return Value

A [`Cancellable`](../cancellable.md) instance that you use to cancel publishing.

## Mentioned in

- [Controlling Publishing with Connectable Publishers](../controlling-publishing-with-connectable-publishers.md)
- [Replacing Foundation Timers with Timer Publishers](../replacing-foundation-timers-with-timer-publishers.md)
