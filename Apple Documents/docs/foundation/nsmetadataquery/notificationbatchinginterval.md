---
title: "notificationBatchingInterval"
path: /documentation/foundation/nsmetadataquery/notificationbatchinginterval
url: https://developer.apple.com/documentation/foundation/nsmetadataquery/notificationbatchinginterval
kind: property
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# notificationBatchingInterval

*Instance Property*

The interval at which notification of updated results occurs.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var notificationBatchingInterval: TimeInterval { get set }
```

## See Also

### Configuring queries

- [`searchScopes`](searchscopes.md) — An array containing the search scopes.
- [`predicate`](predicate.md) — The predicate used to filter query results.
- [`sortDescriptors`](sortdescriptors.md) — An array of sort descriptor objects.
- [`valueListAttributes`](valuelistattributes.md) — An array of attributes whose values are gathered by the query.
- [`groupingAttributes`](groupingattributes.md) — An array of grouping attributes. (read-only)
- [`delegate`](delegate.md) — The query’s delegate.
- [`searchItems`](searchitems.md) — An array of objects that define the query’s scope.
