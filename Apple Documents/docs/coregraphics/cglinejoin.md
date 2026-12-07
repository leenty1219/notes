---
title: "CGLineJoin"
path: /documentation/coregraphics/cglinejoin
url: https://developer.apple.com/documentation/coregraphics/cglinejoin
kind: enum
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGLineJoin

*Enumeration*

Junction types for stroked lines.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CGLineJoin
```

## Overview

A line join specifies how [`strokePath()`](cgcontext/strokepath().md) draws the junction between connected line segments. To set the line join style in a graphics context, you use the function [`setLineJoin(_:)`](cgcontext/setlinejoin(__)~79315a.md).

## Topics

### Constants

- [`CGLineJoin.miter`](cglinejoin/miter.md)
- [`CGLineJoin.round`](cglinejoin/round.md) — A join with a rounded end. Core Graphics draws the line to extend beyond the endpoint of the path. The line ends with a semicircular arc with a radius of 1/2 the line’s width, centered on the endpoint.
- [`CGLineJoin.bevel`](cglinejoin/bevel.md) — A join with a squared-off end. Core Graphics draws the line to extend beyond the endpoint of the path, for a distance of 1/2 the line’s width.

### Initializers

- [`init(rawValue:)`](cglinejoin/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
