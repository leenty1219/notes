---
title: "ConnectablePublisher"
path: /documentation/combine/connectablepublisher
url: https://developer.apple.com/documentation/combine/connectablepublisher
kind: protocol
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ConnectablePublisher

*Protocol*

A publisher that provides an explicit means of connecting and canceling publication.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
protocol ConnectablePublisher<Output, Failure> : Publisher
```

## Mentioned in

- [Controlling Publishing with Connectable Publishers](controlling-publishing-with-connectable-publishers.md)
- [Replacing Foundation Timers with Timer Publishers](replacing-foundation-timers-with-timer-publishers.md)

## Overview

Use a [`ConnectablePublisher`](connectablepublisher.md) when you need to perform additional configuration or setup prior to producing any elements.

This publisher doesn’t produce any elements until you call its [`connect()`](connectablepublisher/connect().md) method.

Use [`makeConnectable()`](publisher/makeconnectable().md) to create a [`ConnectablePublisher`](connectablepublisher.md) from any publisher whose failure type is [`Never`](../swift/never.md).

## Topics

### Performing explicit connections

- [`connect()`](connectablepublisher/connect().md) — Connects to the publisher, allowing it to produce elements, and returns an instance with which to cancel publishing.

### Connecting automatically

- [`autoconnect()`](connectablepublisher/autoconnect().md) — Automates the process of connecting or disconnecting from this connectable publisher.

## Relationships

### Inherits From

- [`Publisher`](publisher.md) — Declares that a type can transmit a sequence of values over time.

### Conforming Types

- [`Publishers.MakeConnectable`](publishers/makeconnectable.md) — A publisher that provides explicit connectability to another publisher.
- [`Publishers.Multicast`](publishers/multicast.md) — A publisher that uses a subject to deliver elements to multiple subscribers.

## See Also

### Connectable Publishers

- [Controlling Publishing with Connectable Publishers](controlling-publishing-with-connectable-publishers.md) — Coordinate when publishers start sending elements to subscribers.
