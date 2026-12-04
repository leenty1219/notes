---
title: "objc_AssociationPolicy.OBJC_ASSOCIATION_COPY"
path: /documentation/objectivec/objc_associationpolicy/objc_association_copy
url: https://developer.apple.com/documentation/objectivec/objc_associationpolicy/objc_association_copy
kind: case
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# objc_AssociationPolicy.OBJC_ASSOCIATION_COPY

*Case*

Specifies that the associated object is copied, and that the association is made atomically.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case OBJC_ASSOCIATION_COPY
```

## See Also

### Enumeration Cases

- [`objc_AssociationPolicy.OBJC_ASSOCIATION_ASSIGN`](objc_association_assign.md) — Specifies an unsafe unretained reference to the associated object.
- [`objc_AssociationPolicy.OBJC_ASSOCIATION_COPY_NONATOMIC`](objc_association_copy_nonatomic.md) — Specifies that the associated object is copied, and that the association is not made atomically.
- [`objc_AssociationPolicy.OBJC_ASSOCIATION_RETAIN`](objc_association_retain.md) — Specifies a strong reference to the associated object, and that the association is made atomically.
- [`objc_AssociationPolicy.OBJC_ASSOCIATION_RETAIN_NONATOMIC`](objc_association_retain_nonatomic.md) — Specifies a strong reference to the associated object, and that the association is not made atomically.
