---
title: "differenceFromArray:"
path: /documentation/foundation/nsarray/differencefromarray:
url: https://developer.apple.com/documentation/foundation/nsarray/differencefromarray:
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# differenceFromArray:

*Instance Method*

Compares two arrays to create a difference object that represents the changes between them.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```occ
- (NSOrderedCollectionDifference<id> *) differenceFromArray:(NSArray<id> *) other;
```

## Discussion

The difference method creates the difference object by comparing objects within the arrays with the `isEqual:` method.

The following example computes the difference between two arrays:

```objc
NSArray *original = @[@"1", @"2"];
NSArray *modified = @[@"1", @"2", @"3"];

NSOrderedCollectionDifference *diff = [modified differenceFromArray:original];
// diff.hasChanges == TRUE
// diff.insertions.count == 1
// diff.removals.count == 0
```

## See Also

### Comparing with Another Array

- [`differenceFromArray:withOptions:`](differencefromarray_withoptions_~126b31.md) — Compares two arrays, with options, to create a difference object that represents the changes between them.
- [`differenceFromArray:withOptions:usingEquivalenceTest:`](differencefromarray_withoptions_usingequivalencetest_~99e5b0.md) — Compares two arrays, using the provided block and with options, to create a difference object that represents the changes between them.
- [`NSOrderedCollectionDifference`](../nsorderedcollectiondifference.md) — An object representing the difference between two ordered collections.
- [`NSOrderedCollectionDifferenceCalculationOptions`](../nsorderedcollectiondifferencecalculationoptions.md) — Constants that specify the options to use when creating an ordered collection difference.
