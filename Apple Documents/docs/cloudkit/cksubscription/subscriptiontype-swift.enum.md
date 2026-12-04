---
title: "CKSubscription.SubscriptionType"
path: /documentation/cloudkit/cksubscription/subscriptiontype-swift.enum
url: https://developer.apple.com/documentation/cloudkit/cksubscription/subscriptiontype-swift.enum
kind: enum
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 6.0+"
---

# CKSubscription.SubscriptionType

*Enumeration*

Constants that identify a subscription’s behavior.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 6.0+

```swift
enum SubscriptionType
```

## Topics

### Subscription Types

- [`CKSubscription.SubscriptionType.query`](subscriptiontype-swift.enum/query.md) — A constant that indicates the subscription is query-based.
- [`CKSubscription.SubscriptionType.database`](subscriptiontype-swift.enum/database.md) — A constant that indicates the subscription is database-based.
- [`CKSubscription.SubscriptionType.recordZone`](subscriptiontype-swift.enum/recordzone.md) — A constant that indicates the subscription is zone-based.

### Initializers

- [`init(rawValue:)`](subscriptiontype-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing the Subscription Metadata

- [`subscriptionID`](subscriptionid-6fp3j.md) — The subscription’s unique identifier.
- [`CKSubscription.ID`](id.md) — A type that represents a subscription’s identifier.
- [`subscriptionType`](subscriptiontype-swift.property.md) — The behavior that a subscription provides.
