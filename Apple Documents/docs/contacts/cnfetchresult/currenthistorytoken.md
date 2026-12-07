---
title: "currentHistoryToken"
path: /documentation/contacts/cnfetchresult/currenthistorytoken
url: https://developer.apple.com/documentation/contacts/cnfetchresult/currenthistorytoken
kind: property
module: Contacts
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+"
---

# currentHistoryToken

*Instance Property*

An opaque token that indicates a point in history in the user’s Contacts database.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+

```swift
var currentHistoryToken: Data { get }
```

## Discussion

Save this token after a successful change history fetch result in your app. Then, set the saved token in [`startingToken`](../cnchangehistoryfetchrequest/startingtoken.md) in a subsequent [`CNChangeHistoryFetchRequest`](../cnchangehistoryfetchrequest.md) to receive changes after that point in history.

## See Also

### Accessing results

- [`value`](value.md) — The result of the fetch request, expressed as the value type you specify.
