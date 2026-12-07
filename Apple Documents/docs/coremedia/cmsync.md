---
title: "CMSync"
path: /documentation/coremedia/cmsync
url: https://developer.apple.com/documentation/coremedia/cmsync
kind: struct
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSync

*Structure*

A type that represents time syncing.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct CMSync
```

## Topics

### Constants

- [`CMSync.Error`](cmsync/error.md) — Constants that describe syncing errors.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data Types

- [`CMTimebase`](cmtimebase.md) — A model of a timeline under application control.
- [`CMSyncProtocol`](cmsyncprotocol.md) — A type that provides behavior for syncing time.
