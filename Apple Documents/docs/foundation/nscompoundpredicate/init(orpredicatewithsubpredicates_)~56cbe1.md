---
title: "init(orPredicateWithSubpredicates:)"
path: /documentation/foundation/nscompoundpredicate/init(orpredicatewithsubpredicates:)
url: https://developer.apple.com/documentation/foundation/nscompoundpredicate/init(orpredicatewithsubpredicates:)
kind: init
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(orPredicateWithSubpredicates:)

*Initializer*

Returns a new predicate that you form using an OR operation on the predicates in a specified array.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(orPredicateWithSubpredicates subpredicates: [NSPredicate])
```

## Parameters

- `subpredicates`: An array of `NSPredicate` objects.

## Return Value

A new predicate formed by OR-ing the predicates specified by `subpredicates`.

## Discussion

An OR predicate with no subpredicates evaluates to FALSE.

### Special Considerations

For applications linked on macOS 10.5 or later, the `subpredicates` array is copied. For applications linked on OS X v10.4, the `subpredicates` array is retained (for binary compatibility).

## See Also

### Creating Compound Predicates

- [`init(andPredicateWithSubpredicates:)`](init(andpredicatewithsubpredicates_)~17ae86.md) — Returns a new predicate that you form using an AND operation on the predicates in a specified array.
- [`init(notPredicateWithSubpredicate:)`](init(notpredicatewithsubpredicate_)~e408f1.md) — Returns a new predicate that you form using a NOT operation on a specified predicate.
- [`init(type:subpredicates:)`](init(type_subpredicates_)~7e58a2.md) — Returns the receiver that a specified type initializes using predicates from a specified array.
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Creates a predicate by decoding from the coder you specify.
