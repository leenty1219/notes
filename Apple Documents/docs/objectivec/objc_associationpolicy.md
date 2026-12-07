---
title: "objc_AssociationPolicy"
path: /documentation/objectivec/objc_associationpolicy
url: https://developer.apple.com/documentation/objectivec/objc_associationpolicy
kind: enum
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# objc_AssociationPolicy

*Enumeration*

Type to specify the behavior of an association.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum objc_AssociationPolicy
```

## Topics

### Enumeration Cases

- [`objc_AssociationPolicy.OBJC_ASSOCIATION_ASSIGN`](objc_associationpolicy/objc_association_assign.md) — Specifies an unsafe unretained reference to the associated object.
- [`objc_AssociationPolicy.OBJC_ASSOCIATION_COPY`](objc_associationpolicy/objc_association_copy.md) — Specifies that the associated object is copied, and that the association is made atomically.
- [`objc_AssociationPolicy.OBJC_ASSOCIATION_COPY_NONATOMIC`](objc_associationpolicy/objc_association_copy_nonatomic.md) — Specifies that the associated object is copied, and that the association is not made atomically.
- [`objc_AssociationPolicy.OBJC_ASSOCIATION_RETAIN`](objc_associationpolicy/objc_association_retain.md) — Specifies a strong reference to the associated object, and that the association is made atomically.
- [`objc_AssociationPolicy.OBJC_ASSOCIATION_RETAIN_NONATOMIC`](objc_associationpolicy/objc_association_retain_nonatomic.md) — Specifies a strong reference to the associated object, and that the association is not made atomically.

### Initializers

- [`init(rawValue:)`](objc_associationpolicy/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
