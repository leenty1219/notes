---
title: "EKSourceType"
path: /documentation/eventkit/eksourcetype
url: https://developer.apple.com/documentation/eventkit/eksourcetype
kind: enum
module: EventKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# EKSourceType

*Enumeration*

The type of source object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
enum EKSourceType
```

## Overview

The [`sourceType`](eksource/sourcetype.md) property will be set to one of these values.

## Topics

### EventKit Source Types

- [`EKSourceType.local`](eksourcetype/local.md) — Represents a local source.
- [`EKSourceType.exchange`](eksourcetype/exchange.md) — Represents an Exchange source.
- [`EKSourceType.calDAV`](eksourcetype/caldav.md) — Represents a CalDAV or iCloud source.
- [`EKSourceType.mobileMe`](eksourcetype/mobileme.md) — Represents a MobileMe source.
- [`EKSourceType.subscribed`](eksourcetype/subscribed.md) — Represents a subscribed source.
- [`EKSourceType.birthdays`](eksourcetype/birthdays.md) — Represents a birthday source.

### Initializers

- [`init(rawValue:)`](eksourcetype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing Source Properties

- [`sourceIdentifier`](eksource/sourceidentifier.md) — A unique identifier for the source object.
- [`sourceType`](eksource/sourcetype.md) — The type of this source object.
- [`title`](eksource/title.md) — The name of this source object.
