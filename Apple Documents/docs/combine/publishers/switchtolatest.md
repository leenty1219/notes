---
title: "Publishers.SwitchToLatest"
path: /documentation/combine/publishers/switchtolatest
url: https://developer.apple.com/documentation/combine/publishers/switchtolatest
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.SwitchToLatest

*Structure*

A publisher that flattens nested publishers.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct SwitchToLatest<P, Upstream> where P : Publisher, P == Upstream.Output, Upstream : Publisher, P.Failure == Upstream.Failure
```

## Overview

Given a publisher that publishes [`Publisher`](../publisher.md) instances, the [`Publishers.SwitchToLatest`](switchtolatest.md) publisher produces a sequence of events from only the most recent one. For example, given the type `AnyPublisher<URLSession.DataTaskPublisher,NSError>`, calling `switchToLatest()` results in the type `SwitchToLatest<(Data, URLResponse), URLError>`. The downstream subscriber sees a continuous stream of `(Data, URLResponse)` elements from what looks like a single [`URLSession.DataTaskPublisher`](../../foundation/urlsession/datataskpublisher.md) even though the elements are coming from different upstream publishers.

When [`Publishers.SwitchToLatest`](switchtolatest.md) receives a new publisher from the upstream publisher, it cancels its previous subscription. Use this feature to prevent earlier publishers from performing unnecessary work, such as creating network request publishers from frequently-updating user interface publishers.

## Topics

### Creating a switch-to-latest Publisher

- [`init(upstream:)`](switchtolatest/init(upstream_)~de2b56.md) — Creates a publisher that “flattens” nested publishers.

### Declaring supporting types

- [`Publishers.SwitchToLatest.Output`](switchtolatest/output.md) — The kind of values published by this publisher.
- [`Publishers.SwitchToLatest.Failure`](switchtolatest/failure.md) — The kind of errors this publisher might publish.

### Inspecting publisher properties

- [`upstream`](switchtolatest/upstream.md) — The publisher from which this publisher receives elements.

## Relationships

### Conforms To

- [`Publisher`](../publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Republishing elements by subscribing to new publishers

- [`Publishers.FlatMap`](flatmap.md) — A publisher that transforms elements from an upstream publisher into a new publisher.
