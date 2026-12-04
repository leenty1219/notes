---
title: "sortDescriptors"
path: /documentation/foundation/nsmetadataquery/sortdescriptors
url: https://developer.apple.com/documentation/foundation/nsmetadataquery/sortdescriptors
kind: property
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# sortDescriptors

*Instance Property*

An array of sort descriptor objects.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var sortDescriptors: [NSSortDescriptor] { get set }
```

## Discussion

Setting this property while a query is running stops the query and discards the current results. The receiver immediately starts a new query.

## See Also

### Configuring queries

- [`searchScopes`](searchscopes.md) — An array containing the search scopes.
- [`predicate`](predicate.md) — The predicate used to filter query results.
- [`valueListAttributes`](valuelistattributes.md) — An array of attributes whose values are gathered by the query.
- [`groupingAttributes`](groupingattributes.md) — An array of grouping attributes. (read-only)
- [`notificationBatchingInterval`](notificationbatchinginterval.md) — The interval at which notification of updated results occurs.
- [`delegate`](delegate.md) — The query’s delegate.
- [`searchItems`](searchitems.md) — An array of objects that define the query’s scope.
