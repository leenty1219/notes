---
title: "havingPredicate"
path: /documentation/coredata/nsfetchrequest/havingpredicate
url: https://developer.apple.com/documentation/coredata/nsfetchrequest/havingpredicate
kind: property
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# havingPredicate

*Instance Property*

The predicate used to filter rows being returned by a query containing a GROUP BY directive.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var havingPredicate: NSPredicate? { get set }
```

## Discussion

If a `havingPredicate` value is supplied, the predicate will be run after. Specifying a `havingPredicate` requires that [`propertiesToGroupBy`](propertiestogroupby.md) also be specified.

## See Also

### Related Documentation

- [`NSFetchRequest`](../nsfetchrequest.md) — A description of search criteria used to retrieve data from a persistent store.

### Grouping and Filtering Dictionary Results

- [`propertiesToGroupBy`](propertiestogroupby.md) — An array of objects that indicates how data should be grouped before a select statement is run in a SQL database.
