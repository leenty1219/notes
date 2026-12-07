---
title: "init(queryString:queryContext:)"
path: /documentation/corespotlight/cssearchquery/init(querystring:querycontext:)
url: https://developer.apple.com/documentation/corespotlight/cssearchquery/init(querystring:querycontext:)
kind: init
module: Core Spotlight
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# init(queryString:queryContext:)

*Initializer*

Initializes and returns a query object with the specified query string and query context.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
init(queryString: String, queryContext: CSSearchQueryContext?)
```

## Return Value

An initialized query object.

## Discussion

- queryString: A formatted string that defines the matching criteria to apply to indexed items. To learn how to construct a query string, see [Create a query string for your search](../searching-for-information-in-your-app.md#Create-a-query-string-for-your-search).

  This parameter must not be `nil`.

  - queryContext: A [`CSSearchQueryContext`](../cssearchquerycontext.md) object that focuses the query results.

## Discussion

After you create and initialize a query object, and call [`start()`](start().md) to begin the query, you can’t update or reuse the query object for a new query.

## See Also

### Creating a query object

- [`init(queryString:attributes:)`](init(querystring_attributes_)~a75c8b.md) — Initializes and returns a query object with the specified query string and item attributes. *(deprecated)*
