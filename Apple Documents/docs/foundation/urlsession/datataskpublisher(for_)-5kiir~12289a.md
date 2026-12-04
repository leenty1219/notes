---
title: "dataTaskPublisher(for:)"
path: /documentation/foundation/urlsession/datataskpublisher(for:)-5kiir
url: https://developer.apple.com/documentation/foundation/urlsession/datataskpublisher(for:)-5kiir
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# dataTaskPublisher(for:)

*Instance Method*

Returns a publisher that wraps a URL session data task for a given URL.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func dataTaskPublisher(for url: URL) -> URLSession.DataTaskPublisher
```

## Parameters

- `url`: The URL for which to create a data task.

## Mentioned in

- [Processing URL session data task results with Combine](../processing-url-session-data-task-results-with-combine.md)

## Discussion

The publisher publishes data when the task completes, or terminates if the task fails with an error.

## See Also

### Performing tasks as a Combine Publisher

- [Processing URL session data task results with Combine](../processing-url-session-data-task-results-with-combine.md) — Use a chain of asynchronous operators to receive and process data fetched from a URL.
- [`dataTaskPublisher(for:)`](datataskpublisher(for_)-61v3e~d7a1b2.md) — Returns a publisher that wraps a URL session data task for a given URL request.
- [`URLSession.DataTaskPublisher`](datataskpublisher.md) — A publisher that delivers the results of performing URL session data tasks.
