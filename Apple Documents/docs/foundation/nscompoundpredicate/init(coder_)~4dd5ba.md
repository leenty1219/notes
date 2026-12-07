---
title: "init(coder:)"
path: /documentation/foundation/nscompoundpredicate/init(coder:)
url: https://developer.apple.com/documentation/foundation/nscompoundpredicate/init(coder:)
kind: init
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(coder:)

*Initializer*

Creates a predicate by decoding from the coder you specify.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(coder: NSCoder)
```

## Parameters

- `coder`: The coder to read data from.

## See Also

### Creating Compound Predicates

- [`init(andPredicateWithSubpredicates:)`](init(andpredicatewithsubpredicates_)~17ae86.md) — Returns a new predicate that you form using an AND operation on the predicates in a specified array.
- [`init(notPredicateWithSubpredicate:)`](init(notpredicatewithsubpredicate_)~e408f1.md) — Returns a new predicate that you form using a NOT operation on a specified predicate.
- [`init(orPredicateWithSubpredicates:)`](init(orpredicatewithsubpredicates_)~56cbe1.md) — Returns a new predicate that you form using an OR operation on the predicates in a specified array.
- [`init(type:subpredicates:)`](init(type_subpredicates_)~7e58a2.md) — Returns the receiver that a specified type initializes using predicates from a specified array.
