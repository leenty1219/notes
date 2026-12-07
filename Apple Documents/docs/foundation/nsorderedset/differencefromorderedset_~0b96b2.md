---
title: "differenceFromOrderedSet:"
path: /documentation/foundation/nsorderedset/differencefromorderedset:
url: https://developer.apple.com/documentation/foundation/nsorderedset/differencefromorderedset:
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# differenceFromOrderedSet:

*Instance Method*

Compares two ordered sets to create a difference object that represents the changes between them.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```occ
- (NSOrderedCollectionDifference<id> *) differenceFromOrderedSet:(NSOrderedSet<id> *) other;
```

## Discussion

The difference method creates the difference object by comparing objects within the ordered sets with the `isEqual:` method.

The following example computes the difference between two ordered sets:

```objc
NSOrderedSet *original = [NSOrderedSet orderedSetWithObjects:@"1", @"2", nil];
NSOrderedSet *modified = [NSOrderedSet orderedSetWithObjects:@"1", @"2", @"3", nil];

NSOrderedCollectionDifference *diff = [modified differenceFromOrderedSet:original];
NSLog(@"diff is: %@", diff.debugDescription);
// diff.hasChanges == true
// diff.insertions.count == 1
// diff.removals.count == 0
```

## See Also

### Comparing with Another Set

- [`differenceFromOrderedSet:withOptions:`](differencefromorderedset_withoptions_~1f8595.md) — Compares two ordered sets, with options, to create a difference object that represents the changes between them.
- [`differenceFromOrderedSet:withOptions:usingEquivalenceTest:`](differencefromorderedset_withoptions_usingequivalencetest_~4ffee2.md) — Compares two ordered sets, using the provided block and with options, to create a difference object that represents the changes between them.
- [`NSOrderedCollectionDifference`](../nsorderedcollectiondifference.md) — An object representing the difference between two ordered collections.
- [`NSOrderedCollectionDifferenceCalculationOptions`](../nsorderedcollectiondifferencecalculationoptions.md) — Constants that specify the options to use when creating an ordered collection difference.
