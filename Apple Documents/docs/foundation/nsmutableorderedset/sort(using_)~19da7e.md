---
title: "sort(using:)"
path: /documentation/foundation/nsmutableorderedset/sort(using:)
url: https://developer.apple.com/documentation/foundation/nsmutableorderedset/sort(using:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# sort(using:)

*Instance Method*

Sorts the receiving ordered set using a given array of sort descriptors.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func sort(using sortDescriptors: [NSSortDescriptor])
```

## Parameters

- `sortDescriptors`: An array containing the `NSSortDescriptor` objects to use to sort the receiving ordered set’s contents.

## Discussion

See [`NSSortDescriptor`](../nssortdescriptor.md) for additional information.

## See Also

### Sorting Entries

- [`sort(comparator:)`](sort(comparator_)~7a5f69.md) — Sorts the mutable ordered set using the comparison method specified by the comparator block.
- [`sort(options:usingComparator:)`](sort(options_usingcomparator_)~704d33.md) — Sorts the mutable ordered set using the specified options and the comparison method specified by a given comparator block.
- [`sortRange(_:options:usingComparator:)`](sortrange(__options_usingcomparator_)~cea0f3.md) — Sorts the specified range of the mutable ordered set using the specified options and the comparison method specified by a given comparator block.
