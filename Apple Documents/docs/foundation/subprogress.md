---
title: "Subprogress"
path: /documentation/foundation/subprogress
url: https://developer.apple.com/documentation/foundation/subprogress
kind: struct
module: Foundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# Subprogress

*Structure*

Subprogress is used to establish parent-child relationship between two instances of `ProgressManager`.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct Subprogress
```

## Overview

Subprogress is returned from a call to `subprogress(assigningCount:)` by a parent ProgressManager. A child ProgressManager is then returned by calling `start(totalCount:)` on a Subprogress.

## Topics

### Instance Methods

- [`start(totalCount:)`](subprogress/start(totalcount_)~b35eb8.md) — Instantiates a ProgressManager which is a child to the parent from which `self` is returned.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
