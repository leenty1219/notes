---
title: "CKQuerySubscription.Options"
path: /documentation/cloudkit/ckquerysubscription/options
url: https://developer.apple.com/documentation/cloudkit/ckquerysubscription/options
kind: struct
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 6.0+"
---

# CKQuerySubscription.Options

*Structure*

Configuration options for a query subscription.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct Options
```

## Topics

### Creating Query Subscription Options

- [`init(rawValue:)`](options/init(rawvalue_)~856649.md) — Creates a query subscription option using the specified raw value.

### Accessing Subscription Options

- [`firesOnRecordCreation`](options/firesonrecordcreation.md) — An option that instructs CloudKit to send a push notification when it creates a record that matches a subscription’s criteria.
- [`firesOnRecordDeletion`](options/firesonrecorddeletion.md) — An option that instructs CloudKit to send a push notification when it deletes a record that matches a subscription’s criteria.
- [`firesOnRecordUpdate`](options/firesonrecordupdate.md) — An option that instructs CloudKit to send a push notification when it modifies a record that matches a subscription’s criteria.
- [`firesOnce`](options/firesonce.md) — An option that instructs CloudKit to send a push notification only once.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Accessing the Subscription Search Parameters

- [`predicate`](predicate.md) — The matching criteria to apply to records.
- [`querySubscriptionOptions`](querysubscriptionoptions.md) — Options that define the behavior of the subscription.
