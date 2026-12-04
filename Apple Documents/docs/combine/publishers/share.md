---
title: "Publishers.Share"
path: /documentation/combine/publishers/share
url: https://developer.apple.com/documentation/combine/publishers/share
kind: class
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.Share

*Class*

A publisher that shares the output of an upstream publisher with multiple subscribers.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
final class Share<Upstream> where Upstream : Publisher
```

## Overview

This publisher type supports multiple subscribers, all of whom receive unchanged elements and completion states from the upstream publisher.

> **Tip**
>
> [`Publishers.Share`](share.md) is effectively a combination of the [`Publishers.Multicast`](multicast.md) and [`PassthroughSubject`](../passthroughsubject.md) publishers, with an implicit [`autoconnect()`](../connectablepublisher/autoconnect().md).

Be aware that [`Publishers.Share`](share.md) is a class rather than a structure like most other publishers. Use this type when you need a publisher instance that uses reference semantics.

## Topics

### Creating a share publisher

- [`init(upstream:)`](share/init(upstream_)~de2b56.md) — Creates a publisher that shares the output of an upstream publisher with multiple subscribers.

### Declaring supporting types

- [`Publishers.Share.Output`](share/output.md) — The kind of values published by this publisher.
- [`Publishers.Share.Failure`](share/failure.md) — The kind of errors this publisher might publish.

### Inspecting publisher properties

- [`upstream`](share/upstream.md) — The publisher from which this publisher receives elements.

### Comparing publishers

- [`==(_:_:)`](share/==(____)~01cdb1.md) — Returns a Boolean value that indicates whether two publishers are equivalent.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Publisher`](../publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Working with multiple subscribers

- [`Publishers.Multicast`](multicast.md) — A publisher that uses a subject to deliver elements to multiple subscribers.
