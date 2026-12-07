---
title: "autoconnect()"
path: /documentation/combine/connectablepublisher/autoconnect()
url: https://developer.apple.com/documentation/combine/connectablepublisher/autoconnect()
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# autoconnect()

*Instance Method*

Automates the process of connecting or disconnecting from this connectable publisher.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func autoconnect() -> Publishers.Autoconnect<Self>
```

## Return Value

A publisher which automatically connects to its upstream connectable publisher.

## Mentioned in

- [Controlling Publishing with Connectable Publishers](../controlling-publishing-with-connectable-publishers.md)
- [Replacing Foundation Timers with Timer Publishers](../replacing-foundation-timers-with-timer-publishers.md)

## Discussion

Use [`autoconnect()`](autoconnect().md) to simplify working with [`ConnectablePublisher`](../connectablepublisher.md) instances, such as [`Timer.TimerPublisher`](../../foundation/timer/timerpublisher.md) in the Foundation framework.

In the following example, the [`publish(every:tolerance:on:in:options:)`](../../foundation/timer/publish(every_tolerance_on_in_options_)~e5f62c.md) operator creates a [`Timer.TimerPublisher`](../../foundation/timer/timerpublisher.md), which is a [`ConnectablePublisher`](../connectablepublisher.md). As a result, subscribers don’t receive any values until after a call to [`connect()`](connect().md). For convenience when working with a single subscriber, the [`autoconnect()`](autoconnect().md) operator performs the [`connect()`](connect().md) call when attached to by the subscriber.

```swift
cancellable = Timer.publish(every: 1, on: .main, in: .default)
    .autoconnect()
    .sink { date in
        print ("Date now: \(date)")
    }
```
