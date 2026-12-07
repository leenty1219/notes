---
title: "conferenceDetails"
path: /documentation/eventkit/ekvirtualconferencedescriptor/conferencedetails
url: https://developer.apple.com/documentation/eventkit/ekvirtualconferencedescriptor/conferencedetails
kind: property
module: EventKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+, watchOS 8.0+"
---

# conferenceDetails

*Instance Property*

Additional information about the conference that users may find helpful.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+, watchOS 8.0+

```swift
var conferenceDetails: String? { get }
```

## See Also

### Configuring Virtual Conferences

- [`title`](title.md) — The user-visible name of the virtual conference.
- [`urlDescriptors`](urldescriptors.md) — An array that contains objects with details about where to join the virtual conference.
- [`EKVirtualConferenceURLDescriptor`](../ekvirtualconferenceurldescriptor.md) — Details about how users join a virtual conference, including a title and URL.
