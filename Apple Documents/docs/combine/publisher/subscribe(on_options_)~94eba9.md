---
title: "subscribe(on:options:)"
path: /documentation/combine/publisher/subscribe(on:options:)
url: https://developer.apple.com/documentation/combine/publisher/subscribe(on:options:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# subscribe(on:options:)

*Instance Method*

Specifies the scheduler on which to perform subscribe, cancel, and request operations.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func subscribe<S>(on scheduler: S, options: S.SchedulerOptions? = nil) -> Publishers.SubscribeOn<Self, S> where S : Scheduler
```

## Parameters

- `scheduler`: The scheduler used to send messages to upstream publishers.
- `options`: Options that customize the delivery of elements.

## Return Value

A publisher which performs upstream operations on the specified scheduler.

## Discussion

In contrast with [`receive(on:options:)`](receive(on_options_)~a478b9.md), which affects downstream messages, [`subscribe(on:options:)`](subscribe(on_options_)~94eba9.md) changes the execution context of upstream messages.

In the following example, the [`subscribe(on:options:)`](subscribe(on_options_)~94eba9.md) operator causes `ioPerformingPublisher` to receive requests on `backgroundQueue`, while the [`receive(on:options:)`](receive(on_options_)~a478b9.md) causes `uiUpdatingSubscriber` to receive elements and completion on `RunLoop.main`.

```swift
let ioPerformingPublisher == // Some publisher.
let uiUpdatingSubscriber == // Some subscriber that updates the UI.

ioPerformingPublisher
    .subscribe(on: backgroundQueue)
    .receive(on: RunLoop.main)
    .subscribe(uiUpdatingSubscriber)
```

Using [`subscribe(on:options:)`](subscribe(on_options_)~94eba9.md) also causes the upstream publisher to perform [`cancel()`](../cancellable/cancel().md) using the specfied scheduler.

## See Also

### Specifying schedulers

- [`receive(on:options:)`](receive(on_options_)~a478b9.md) — Specifies the scheduler on which to receive elements from the publisher.
