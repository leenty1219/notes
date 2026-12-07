---
title: "CMSync.Error"
path: /documentation/coremedia/cmsync/error
url: https://developer.apple.com/documentation/coremedia/cmsync/error
kind: struct
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSync.Error

*Structure*

Constants that describe syncing errors.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct Error
```

## Topics

### Constants

- [`allocationFailed`](error/allocationfailed.md) — A sync error that indicates the memory allocation fails.
- [`invalidParameter`](error/invalidparameter.md) — A sync error that indicates a parameter isn’t valid.
- [`missingRequiredParameter`](error/missingrequiredparameter.md) — A sync error that indicates a missing parameter.
- [`rateMustBeNonZero`](error/ratemustbenonzero.md) — A sync error that indicates the rate must not be zero.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
