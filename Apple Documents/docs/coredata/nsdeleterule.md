---
title: "NSDeleteRule"
path: /documentation/coredata/nsdeleterule
url: https://developer.apple.com/documentation/coredata/nsdeleterule
kind: enum
module: Core Data
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# NSDeleteRule

*Enumeration*

Constants that determine what happens when you delete a relationship’s owning managed object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum NSDeleteRule
```

## Topics

### Delete Rules

- [`NSDeleteRule.noActionDeleteRule`](nsdeleterule/noactiondeleterule.md) — A rule that prevents modification of the referenced managed objects.
- [`NSDeleteRule.nullifyDeleteRule`](nsdeleterule/nullifydeleterule.md) — A rule that nullifies the inverse relationship of the referenced managed objects.
- [`NSDeleteRule.cascadeDeleteRule`](nsdeleterule/cascadedeleterule.md) — A rule that deletes the referenced managed objects.
- [`NSDeleteRule.denyDeleteRule`](nsdeleterule/denydeleterule.md) — A rule that prevents the deletion of the owning managed object if the relationship has references to other objects.

### Initializers

- [`init(rawValue:)`](nsdeleterule/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring Delete Behavior

- [`deleteRule`](nsrelationshipdescription/deleterule.md) — The rule to apply when you delete the relationship’s owning managed object.
