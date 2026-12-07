---
title: "CSUserQueryContext"
path: /documentation/corespotlight/csuserquerycontext
url: https://developer.apple.com/documentation/corespotlight/csuserquerycontext
kind: class
module: Core Spotlight
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# CSUserQueryContext

*Class*

The configuration details to apply to a user query.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
class CSUserQueryContext
```

## Mentioned in

- [Building a search interface for your app](building-a-search-interface-for-your-app.md)

## Overview

Use an instance of `CSUserQueryContext` to configure the search parameters for a [`CSUserQuery`](csuserquery.md) object. This object stores configuration details that the query uses to modify the search results it delivers. For example, use this object to specify the maximum number of results or suggestions you want the query to return. You can also use it to enable or disable the ranking of results by Spotlight.

For information about search filters and other configurable query parameters, see the parent class [`CSSearchQueryContext`](cssearchquerycontext.md).

## Topics

### Creating a query context

- [`init(currentSuggestion:)`](csuserquerycontext/init(currentsuggestion_)~edcfe7.md) — Creates a new query context object with an optional suggested search string.

### Configuring search options

- [`maxResultCount`](csuserquerycontext/maxresultcount.md) — The maximum number of search results for the query to return.
- [`maxSuggestionCount`](csuserquerycontext/maxsuggestioncount.md) — The maximum number of suggested text completions for the query to return.
- [`disableSemanticSearch`](csuserquerycontext/disablesemanticsearch.md) — A Boolean value that indicates whether to exclude semantic-based search results from the output.

### Configuring the ranked results behavior

- [`enableRankedResults`](csuserquerycontext/enablerankedresults.md) — A Boolean value that indicates whether the query sorts results by their relevance.
- [`maxRankedResultCount`](csuserquerycontext/maxrankedresultcount.md) — The maximum number of ranked results to return during the query.

## Relationships

### Inherits From

- [`CSSearchQueryContext`](cssearchquerycontext.md) — The behavior configuration to use for a search query.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Queries

- [Building a search interface for your app](building-a-search-interface-for-your-app.md) — Add a search interface to your app to execute Spotlight queries and offer suggested text completions.
- [Searching for information in your app](searching-for-information-in-your-app.md) — Search for app-specific content and refine search results using predicates and filters.
- [`CSUserQuery`](csuserquery.md) — A type you use to initiate searches from your interface and offer suggested text completions.
- [`CSSearchQuery`](cssearchquery.md) — A type you use to programmatically search the indexed app content.
- [`CSSearchQueryContext`](cssearchquerycontext.md) — The behavior configuration to use for a search query.
- [`CSSuggestion`](cssuggestion.md) — The kind of suggestion to use in a query.
