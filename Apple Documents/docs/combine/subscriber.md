---
title: "Subscriber"
path: /documentation/combine/subscriber
url: https://developer.apple.com/documentation/combine/subscriber
kind: protocol
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Subscriber

*Protocol*

A protocol that declares a type that can receive input from a publisher.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
protocol Subscriber<Input, Failure> : CustomCombineIdentifierConvertible
```

## Mentioned in

- [Processing Published Elements with Subscribers](processing-published-elements-with-subscribers.md)
- [Receiving and Handling Events with Combine](receiving-and-handling-events-with-combine.md)
- [Controlling Publishing with Connectable Publishers](controlling-publishing-with-connectable-publishers.md)
- [Using Combine for Your App’s Asynchronous Code](using-combine-for-your-app-s-asynchronous-code.md)

## Overview

A [`Subscriber`](subscriber.md) instance receives a stream of elements from a [`Publisher`](publisher.md), along with life cycle events describing changes to their relationship. A given subscriber’s [`Input`](subscriber/input.md) and [`Failure`](subscriber/failure.md) associated types must match the [`Output`](publisher/output.md) and [`Failure`](publisher/failure.md) of its corresponding publisher.

You connect a subscriber to a publisher by calling the publisher’s [`subscribe(_:)`](publisher/subscribe(__)-4u8kn~5b0d5c.md) method.  After making this call, the publisher invokes the subscriber’s [`receive(subscription:)`](subscriber/receive(subscription_)~ff78dc.md) method. This gives the subscriber a [`Subscription`](subscription.md) instance, which it uses to demand elements from the publisher, and to optionally cancel the subscription. After the subscriber makes an initial demand, the publisher calls [`receive(_:)`](subscriber/receive(__)~3c79b9.md), possibly asynchronously, to deliver newly-published elements. If the publisher stops publishing, it calls [`receive(completion:)`](subscriber/receive(completion_)~1fb3fb.md), using a parameter of type [`Subscribers.Completion`](subscribers/completion.md) to indicate whether publishing completes normally or with an error.

Combine provides the following subscribers as operators on the [`Publisher`](publisher.md) type:

- [`sink(receiveCompletion:receiveValue:)`](publisher/sink(receivecompletion_receivevalue_)~5bc5d6.md) executes arbitrary closures when it receives a completion signal and each time it receives a new element.
- [`assign(to:on:)`](publisher/assign(to_on_)~8f1ebe.md) writes each newly-received value to a property identified by a key path on a given instance.

## Topics

### Declaring supporting types

- [`Input`](subscriber/input.md) — The kind of values this subscriber receives.
- [`Failure`](subscriber/failure.md) — The kind of errors this subscriber might receive.

### Receiving elements

- [`receive(_:)`](subscriber/receive(__)~3c79b9.md) — Tells the subscriber that the publisher has produced an element.
- [`receive()`](subscriber/receive().md) — Tells the subscriber that a publisher of void elements is ready to receive further requests.

### Receiving life cycle events

- [`receive(subscription:)`](subscriber/receive(subscription_)~ff78dc.md) — Tells the subscriber that it has successfully subscribed to the publisher and may request items.
- [`receive(completion:)`](subscriber/receive(completion_)~1fb3fb.md) — Tells the subscriber that the publisher has completed publishing, either normally or with an error.
- [`Subscribers.Completion`](subscribers/completion.md) — A signal that a publisher doesn’t produce additional elements, either due to normal completion or an error.

## Relationships

### Inherits From

- [`CustomCombineIdentifierConvertible`](customcombineidentifierconvertible.md) — A protocol for uniquely identifying publisher streams.

### Conforming Types

- [`AnySubscriber`](anysubscriber.md) — A type-erasing subscriber.
- [`Subscribers.Assign`](subscribers/assign.md) — A simple subscriber that assigns received elements to a property indicated by a key path.
- [`Subscribers.Sink`](subscribers/sink.md) — A simple subscriber that requests an unlimited number of values upon subscription.

## See Also

### Subscribers

- [Processing Published Elements with Subscribers](processing-published-elements-with-subscribers.md) — Apply back pressure to precisely control when publishers produce elements.
- [`Subscribers`](subscribers.md) — A namespace for types that serve as subscribers.
- [`AnySubscriber`](anysubscriber.md) — A type-erasing subscriber.
- [`Subscription`](subscription.md) — A protocol representing the connection of a subscriber to a publisher.
- [`Subscriptions`](subscriptions.md) — A namespace for symbols related to subscriptions.
