---
title: "Publishers.MakeConnectable"
path: /documentation/combine/publishers/makeconnectable
url: https://developer.apple.com/documentation/combine/publishers/makeconnectable
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.MakeConnectable

*Structure*

A publisher that provides explicit connectability to another publisher.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct MakeConnectable<Upstream> where Upstream : Publisher
```

## Mentioned in

- [Controlling Publishing with Connectable Publishers](../controlling-publishing-with-connectable-publishers.md)

## Overview

[`Publishers.MakeConnectable`](makeconnectable.md) is a [`ConnectablePublisher`](../connectablepublisher.md), which allows you to perform configuration before publishing any elements. Call [`connect()`](../connectablepublisher/connect().md) on this publisher when you want to attach to its upstream publisher and start producing elements.

Use the [`makeConnectable()`](../publisher/makeconnectable().md) operator to wrap an upstream publisher with an instance of this publisher.

## Topics

### Creating a connectable publisher

- [`init(upstream:)`](makeconnectable/init(upstream_)~de2b56.md) — Creates a connectable publisher, attached to the provide upstream publisher.

### Declaring supporting types

- [`Publishers.MakeConnectable.Output`](makeconnectable/output.md) — The kind of values published by this publisher.
- [`Publishers.MakeConnectable.Failure`](makeconnectable/failure.md) — The kind of errors this publisher might publish.

## Relationships

### Conforms To

- [`ConnectablePublisher`](../connectablepublisher.md) — A publisher that provides an explicit means of connecting and canceling publication.
- [`Publisher`](../publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Using explicit publisher connections

- [`Publishers.Autoconnect`](autoconnect.md) — A publisher that automatically connects to an upstream connectable publisher.
