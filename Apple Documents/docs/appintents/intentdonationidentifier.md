---
title: "IntentDonationIdentifier"
path: /documentation/appintents/intentdonationidentifier
url: https://developer.apple.com/documentation/appintents/intentdonationidentifier
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# IntentDonationIdentifier

*Structure*

An opaque type that identifies a specific donation to the system.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct IntentDonationIdentifier
```

## Overview

When you donate an app intent, the system returns a unique `IntentDonationIdentifier` instance so you can refer to that donation later. Use that instance to identify the donation later, and to delete it using an [`IntentDonationManager`](intentdonationmanager.md) if the action no longer applies.

## Relationships

### Conforms To

- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Donation management

- [`IntentDonationManager`](intentdonationmanager.md) — A type you use to teach the system about the actions people take using your app.
- [`IntentDonationMatchingPredicate`](intentdonationmatchingpredicate.md) — A type you use to specify previously donated app intents.
