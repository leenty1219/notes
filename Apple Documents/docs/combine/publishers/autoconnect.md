---
title: "Publishers.Autoconnect"
path: /documentation/combine/publishers/autoconnect
url: https://developer.apple.com/documentation/combine/publishers/autoconnect
kind: class
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.Autoconnect

*Class*

A publisher that automatically connects to an upstream connectable publisher.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class Autoconnect<Upstream> where Upstream : ConnectablePublisher
```

## Overview

This publisher calls [`connect()`](../connectablepublisher/connect().md) on the upstream [`ConnectablePublisher`](../connectablepublisher.md) when first attached to by a subscriber.

## Topics

### Creating an autoconnect publisher

- [`init(upstream:)`](autoconnect/init(upstream_)~de2b56.md) — Creates a publisher that automatically connects to an upstream connectable publisher.

### Declaring supporting types

- [`Publishers.Autoconnect.Output`](autoconnect/output.md) — The kind of values published by this publisher.
- [`Publishers.Autoconnect.Failure`](autoconnect/failure.md) — The kind of errors this publisher might publish.

### Inspecting publisher properties

- [`upstream`](autoconnect/upstream.md) — The publisher from which this publisher receives elements.

## Relationships

### Conforms To

- [`Publisher`](../publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Using explicit publisher connections

- [`Publishers.MakeConnectable`](makeconnectable.md) — A publisher that provides explicit connectability to another publisher.
