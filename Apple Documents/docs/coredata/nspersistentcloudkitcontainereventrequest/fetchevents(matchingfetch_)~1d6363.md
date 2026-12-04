---
title: "fetchEvents(matchingFetch:)"
path: /documentation/coredata/nspersistentcloudkitcontainereventrequest/fetchevents(matchingfetch:)
url: https://developer.apple.com/documentation/coredata/nspersistentcloudkitcontainereventrequest/fetchevents(matchingfetch:)
kind: method
module: Core Data
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# fetchEvents(matchingFetch:)

*Type Method*

Creates a fetch request for events that match a specified fetch request from a persistent CloudKit container.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
class func fetchEvents(matchingFetch fetchRequest: NSFetchRequest<any NSFetchRequestResult>) -> Self
```

## Parameters

- `fetchRequest`: A fetch request to identify matching events.

## Return Value

A request object that fetches persistent CloudKit container events by executing in a managed object context.

## See Also

### Fetching Events

- [`fetchEvents(after:)`](fetchevents(after_)-5izg7~0fc8a9.md) — Creates a fetch request for events after a specified date from a persistent CloudKit container.
- [`fetchEvents(after:)`](fetchevents(after_)-3yfp~f72ec0.md) — Creates a fetch request for events that occur after a specified event from a persistent CloudKit container.
- [`fetchForEvents()`](fetchforevents().md) — Creates a fetch request for all events in a persistent CloudKit container.
- [`resultType`](resulttype.md) — The type of result that the request returns.
