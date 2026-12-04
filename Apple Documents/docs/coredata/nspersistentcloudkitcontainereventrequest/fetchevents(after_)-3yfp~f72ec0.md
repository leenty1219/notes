---
title: "fetchEvents(after:)"
path: /documentation/coredata/nspersistentcloudkitcontainereventrequest/fetchevents(after:)-3yfp
url: https://developer.apple.com/documentation/coredata/nspersistentcloudkitcontainereventrequest/fetchevents(after:)-3yfp
kind: method
module: Core Data
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# fetchEvents(after:)

*Type Method*

Creates a fetch request for events that occur after a specified event from a persistent CloudKit container.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
class func fetchEvents(after event: NSPersistentCloudKitContainer.Event?) -> Self
```

## Parameters

- `event`: An event that precedes other events.

## Return Value

A request object that fetches persistent CloudKit container events by executing in a managed object context.

## See Also

### Fetching Events

- [`fetchEvents(after:)`](fetchevents(after_)-5izg7~0fc8a9.md) — Creates a fetch request for events after a specified date from a persistent CloudKit container.
- [`fetchEvents(matchingFetch:)`](fetchevents(matchingfetch_)~1d6363.md) — Creates a fetch request for events that match a specified fetch request from a persistent CloudKit container.
- [`fetchForEvents()`](fetchforevents().md) — Creates a fetch request for all events in a persistent CloudKit container.
- [`resultType`](resulttype.md) — The type of result that the request returns.
