---
title: "Publishers.Multicast"
path: /documentation/combine/publishers/multicast
url: https://developer.apple.com/documentation/combine/publishers/multicast
kind: class
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.Multicast

*Class*

A publisher that uses a subject to deliver elements to multiple subscribers.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
final class Multicast<Upstream, SubjectType> where Upstream : Publisher, SubjectType : Subject, Upstream.Failure == SubjectType.Failure, Upstream.Output == SubjectType.Output
```

## Mentioned in

- [Controlling Publishing with Connectable Publishers](../controlling-publishing-with-connectable-publishers.md)

## Overview

Use a multicast publisher when you have multiple downstream subscribers, but you want upstream publishers to only process one [`receive(_:)`](../subscriber/receive(__)~3c79b9.md) call per event.

## Topics

### Creating a multicast publisher

- [`init(upstream:createSubject:)`](multicast/init(upstream_createsubject_)~ba909c.md) — Creates a multicast publisher that applies a closure to create a subject that delivers elements to subscribers.

### Declaring supporting types

- [`Publishers.Multicast.Output`](multicast/output.md) — The kind of values published by this publisher.
- [`Publishers.Multicast.Failure`](multicast/failure.md) — The kind of errors this publisher might publish.

### Inspecting publisher properties

- [`upstream`](multicast/upstream.md) — The publisher from which this publisher receives its elements.
- [`createSubject`](multicast/createsubject.md) — A closure that returns a subject each time a subscriber attaches to the multicast publisher.

## Relationships

### Conforms To

- [`ConnectablePublisher`](../connectablepublisher.md) — A publisher that provides an explicit means of connecting and canceling publication.
- [`Publisher`](../publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Working with multiple subscribers

- [`Publishers.Share`](share.md) — A publisher that shares the output of an upstream publisher with multiple subscribers.
