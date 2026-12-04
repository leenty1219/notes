---
title: "Publishers.SetFailureType"
path: /documentation/combine/publishers/setfailuretype
url: https://developer.apple.com/documentation/combine/publishers/setfailuretype
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.SetFailureType

*Structure*

A publisher that appears to send a specified failure type.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct SetFailureType<Upstream, Failure> where Upstream : Publisher, Failure : Error, Upstream.Failure == Never
```

## Overview

The publisher can’t actually fail with the specified type and finishes normally. Use this publisher type when you need to match the error types for two mismatched publishers.

## Topics

### Creating a set failure type publisher

- [`init(upstream:)`](setfailuretype/init(upstream_)~de2b56.md) — Creates a publisher that appears to send a specified failure type.

### Setting failure type

- [`setFailureType(to:)`](setfailuretype/setfailuretype(to_)~5ac4f4.md) — Changes the failure type declared by the upstream publisher.

### Declaring supporting types

- [`Publishers.SetFailureType.Output`](setfailuretype/output.md) — The kind of values published by this publisher.

### Inspecting publisher properties

- [`upstream`](setfailuretype/upstream.md) — The publisher from which this publisher receives elements.

### Comparing publishers

- [`==(_:_:)`](setfailuretype/==(____)~01cdb1.md) — Returns a Boolean value that indicates whether two publishers are equivalent.

### Default Implementations

- [Equatable Implementations](setfailuretype/equatable-implementations.md)

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Publisher`](../publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Mapping elements

- [`Publishers.Map`](map.md) — A publisher that transforms all elements from the upstream publisher with a provided closure.
- [`Publishers.TryMap`](trymap.md) — A publisher that transforms all elements from the upstream publisher with a provided error-throwing closure.
- [`Publishers.MapError`](maperror.md) — A publisher that converts any failure from the upstream publisher into a new error.
- [`Publishers.Scan`](scan.md) — A publisher that transforms elements from the upstream publisher by providing the current element to a closure along with the last value returned by the closure.
- [`Publishers.TryScan`](tryscan.md) — A publisher that transforms elements from the upstream publisher by providing the current element to a failable closure along with the last value returned by the closure.
