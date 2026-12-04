---
title: "CSUserQuery"
path: /documentation/corespotlight/csuserquery
url: https://developer.apple.com/documentation/corespotlight/csuserquery
kind: class
module: Core Spotlight
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# CSUserQuery

*Class*

A type you use to initiate searches from your interface and offer suggested text completions.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
class CSUserQuery
```

## Mentioned in

- [Building a search interface for your app](building-a-search-interface-for-your-app.md)

## Overview

A `CSUserQuery` object provides the back-end support for your app’s search features. Combine this object with your app’s search interface to perform lexical and semantic searches of human-entered search terms. You can configure a query object to return ranked or unranked results. You can also use it to get a list of suggestions to display from your search interface.

When the text in your search control changes, create a query object to begin searching for results based on the current text. You use a query object only once to perform a search. If the text changes again while a previous query is in progress, cancel the old query and execute the new one. For this reason, it’s a good idea to delay the start of each query until there is a sufficient gap between changes.

Configure the query parameters using a [`CSUserQueryContext`](csuserquerycontext.md) object, which you can reuse for multiple queries. The context lets you configure the behavior for ranking results, specify the maximum number of results and suggestions, and filter the results using a predicate string. When you’re ready to start the query, choose one of the following options:

- Get the value of the [`responses`](csuserquery/responses-swift.property.md) property and iterate over the results.
- Configure the [`foundItemsHandler`](cssearchquery/founditemshandler.md) property and call [`start()`](csuserquery/start().md) to execute the query manually.

Each query runs until Spotlight returns the requested maximum number of results. If you don’t specify the maximum number of results, Spotlight runs until it returns all results. To end a search before you receive all the results, call the [`cancel()`](csuserquery/cancel().md) method. Cancelling a query is especially important if you’re about to start a new query with an updated search string.

For more information about configuring a `CSUserQuery` object, see [Building a search interface for your app](building-a-search-interface-for-your-app.md).

## Topics

### Creating a user query

- [`init(userQueryString:userQueryContext:)`](csuserquery/init(userquerystring_userquerycontext_)~add42e.md) — Creates a new user query that searches for the specified term.

### Preparing to search

- [`prepare()`](csuserquery/prepare().md) — Performs one-time tasks that prepare Spotlight to search for content in all search indexes.
- [`prepareProtectionClasses(_:)`](csuserquery/prepareprotectionclasses(__)~85e9f3.md) — Performs one-time tasks that prepare Spotlight to search for content in one or more protected search indexes.

### Executing the query automatically

- [`responses`](csuserquery/responses-swift.property.md) — The matching results and suggestions for the current query string.
- [`suggestions`](csuserquery/suggestions-swift.property.md) — An asynchronous sequence of suggested completions for the current query text.
- [`CSUserQuery.Responses`](csuserquery/responses-swift.struct.md) — An asynchronous sequence that contains the results and suggestions for a query string.
- [`CSUserQuery.Suggestions`](csuserquery/suggestions-swift.struct.md) — An asynchronous sequence that contains the suggested completions for a search string.
- [`CSUserQuery.Item`](csuserquery/item.md) — A search result that the query returns in a response.
- [`CSUserQuery.Suggestion`](csuserquery/suggestion.md) — A suggested text completion for a query’s search term.

### Executing the query with handler blocks

- [`start()`](csuserquery/start().md) — Starts searching the index for items that match the current query string and parameters.
- [`cancel()`](csuserquery/cancel().md) — Cancels the current query operation.
- [`foundSuggestionsHandler`](csuserquery/foundsuggestionshandler.md) — The block to execute when the query delivers a new batch of suggested items.
- [`foundSuggestionCount`](csuserquery/foundsuggestioncount.md) — The number of suggested items the query found so far.

### Improving the quality of ranked results

- [`userEngaged(_:visibleItems:interaction:)`](csuserquery/userengaged(__visibleitems_interaction_)~e0a3c4.md) — Notifies the system that someone engaged with a specific search result in your app’s interface.
- [`userEngaged(_:visibleSuggestions:interaction:)`](csuserquery/userengaged(__visiblesuggestions_interaction_)~bb349c.md) — Notifies the system that someone engaged with a specific text completion in your app’s interface.
- [`CSUserQuery.UserInteractionKind`](csuserquery/userinteractionkind.md) — Constants that indicate how someone engaged with search-related content.

## Relationships

### Inherits From

- [`CSSearchQuery`](cssearchquery.md) — A type you use to programmatically search the indexed app content.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Queries

- [Building a search interface for your app](building-a-search-interface-for-your-app.md) — Add a search interface to your app to execute Spotlight queries and offer suggested text completions.
- [Searching for information in your app](searching-for-information-in-your-app.md) — Search for app-specific content and refine search results using predicates and filters.
- [`CSUserQueryContext`](csuserquerycontext.md) — The configuration details to apply to a user query.
- [`CSSearchQuery`](cssearchquery.md) — A type you use to programmatically search the indexed app content.
- [`CSSearchQueryContext`](cssearchquerycontext.md) — The behavior configuration to use for a search query.
- [`CSSuggestion`](cssuggestion.md) — The kind of suggestion to use in a query.
