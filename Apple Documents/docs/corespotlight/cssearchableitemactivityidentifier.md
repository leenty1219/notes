---
title: "CSSearchableItemActivityIdentifier"
path: /documentation/corespotlight/cssearchableitemactivityidentifier
url: https://developer.apple.com/documentation/corespotlight/cssearchableitemactivityidentifier
kind: var
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# CSSearchableItemActivityIdentifier

*Global Variable*

The key you use to access a searchable item in a user activity object.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
let CSSearchableItemActivityIdentifier: String
```

## Discussion

Use this key to access the unique identifier for the searchable item from the [`userInfo`](../foundation/nsuseractivity/userinfo.md) dictionary of a [`NSUserActivity`](../foundation/nsuseractivity.md) object.

## See Also

### Continuing a search or activity

- [`CSSearchableItemActionType`](cssearchableitemactiontype.md) — Indicates that the activity type to continue is related to a searchable item.
- [`CSQueryContinuationActionType`](csquerycontinuationactiontype.md) — Indicates that the activity type to continue is a search or query.
- [`CSSearchQueryString`](cssearchquerystring.md) — Provides the key for the current query in the info dictionary of the user activity object.
