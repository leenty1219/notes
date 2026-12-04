---
title: "backgroundTaskCancelledReason"
path: /documentation/foundation/urlerror/backgroundtaskcancelledreason-swift.property
url: https://developer.apple.com/documentation/foundation/urlerror/backgroundtaskcancelledreason-swift.property
kind: property
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# backgroundTaskCancelledReason

*Instance Property*

The reason for canceling a background task.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var backgroundTaskCancelledReason: URLError.BackgroundTaskCancelledReason? { get }
```

## Discussion

If the error doesn’t involve cancellation of a background task, this property is `nil`.

## See Also

### Error details

- [`failingURL`](failingurl.md) — The URL which caused a load to fail.
- [`failureURLPeerTrust`](failureurlpeertrust.md) — The state of a failed SSL handshake.
- [`failureURLString`](failureurlstring.md) — The string for the URL which caused a load to fail. *(deprecated)*
- [`downloadTaskResumeData`](downloadtaskresumedata.md) — An opaque data object used to resume a failed download task.
- [`URLError.BackgroundTaskCancelledReason`](backgroundtaskcancelledreason-swift.enum.md) — An enumeration of reasons used to explain the cancellation of a background task.
- [`networkUnavailableReason`](networkunavailablereason-swift.property.md) — The reason the network was unavailable for a task.
- [`URLError.NetworkUnavailableReason`](networkunavailablereason-swift.enum.md) — An enumeration of reasons explaining why a task couldn’t satisfy networking constraints.
