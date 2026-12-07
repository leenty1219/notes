---
title: "init(queryString:attributes:)"
path: /documentation/corespotlight/cssearchquery/init(querystring:attributes:)
url: https://developer.apple.com/documentation/corespotlight/cssearchquery/init(querystring:attributes:)
kind: init
module: Core Spotlight
platforms: "iOS 10.0+ (deprecated 16.0), iPadOS 10.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.12+ (deprecated 13.0), visionOS 1.0+ (deprecated 1.0)"
---

# init(queryString:attributes:)

*Initializer*

Initializes and returns a query object with the specified query string and item attributes.

**Availability:** iOS 10.0+ (deprecated 16.0), iPadOS 10.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.12+ (deprecated 13.0), visionOS 1.0+ (deprecated 1.0)

```swift
convenience init(queryString: String, attributes: [String]?)
```

## Return Value

An initialized query object.

## Discussion

- queryString: A formatted string that defines the matching criteria to apply to indexed items. To learn how to construct a query string, see [Create a query string for your search](../searching-for-information-in-your-app.md#Create-a-query-string-for-your-search).

  This parameter must not be `nil`.

  - attributes: An array of strings that represent the attributes of indexed items. Each string corresponds to a property name that your app can set for an item; for a list of possible properties, see [`CSSearchableItemAttributeSet`](../cssearchableitemattributeset.md). Passing `nil` for this parameter means that the query doesn’t use attributes to find matching items.

## Discussion

After you create and initialize a query object, and call [`start()`](start().md) to begin the query, you can’t update or reuse the query object for a new query.

## See Also

### Creating a query object

- [`init(queryString:queryContext:)`](init(querystring_querycontext_)~cc27fe.md) — Initializes and returns a query object with the specified query string and query context.
