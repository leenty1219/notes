---
title: "NSURLHandle.Status"
path: /documentation/foundation/nsurlhandle/status-swift.enum
url: https://developer.apple.com/documentation/foundation/nsurlhandle/status-swift.enum
kind: enum
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSURLHandle.Status

*Enumeration*

These following constants are defined by `NSURLHandle` and are returned by [`status`](status-c.method.md).

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
enum Status
```

## Topics

### Constants

- [`NSURLHandle.Status.notLoaded`](status-swift.enum/notloaded.md) — The resource data has not been loaded. *(deprecated)*
- [`NSURLHandle.Status.loadSucceeded`](status-swift.enum/loadsucceeded.md) — The resource data was successfully loaded. *(deprecated)*
- [`NSURLHandle.Status.loadInProgress`](status-swift.enum/loadinprogress.md) — The resource data is in the process of loading. *(deprecated)*
- [`NSURLHandle.Status.loadFailed`](status-swift.enum/loadfailed.md) — The resource data failed to load. *(deprecated)*

### Initializers

- [`init(rawValue:)`](status-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
