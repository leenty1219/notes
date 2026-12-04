---
title: "AVAsyncProperty.Status"
path: /documentation/avfoundation/avasyncproperty/status
url: https://developer.apple.com/documentation/avfoundation/avasyncproperty/status
kind: enum
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AVAsyncProperty.Status

*Enumeration*

Loaded status values for asynchronous properties.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@frozen enum Status
```

## Mentioned in

- [Loading media data asynchronously](../loading-media-data-asynchronously.md)

## Topics

### Status values

- [`AVAsyncProperty.Status.notYetLoaded`](status/notyetloaded.md) — The system hasn’t loaded a property value.
- [`AVAsyncProperty.Status.loading`](status/loading.md) — The system is loading the property.
- [`AVAsyncProperty.Status.loaded(_:)`](status/loaded(__)~bd704b.md) — A property value is ready to use.
- [`AVAsyncProperty.Status.failed(_:)`](status/failed(__)~b84328.md) — A property value fails to load.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
