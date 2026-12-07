---
title: "URLSession.DataTaskPublisher"
path: /documentation/foundation/urlsession/datataskpublisher
url: https://developer.apple.com/documentation/foundation/urlsession/datataskpublisher
kind: struct
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# URLSession.DataTaskPublisher

*Structure*

A publisher that delivers the results of performing URL session data tasks.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct DataTaskPublisher
```

## Mentioned in

- [Processing URL session data task results with Combine](../processing-url-session-data-task-results-with-combine.md)

## Topics

### Declaring publisher topography

- [`URLSession.DataTaskPublisher.Output`](datataskpublisher/output.md) — The kind of values published by this publisher.
- [`URLSession.DataTaskPublisher.Failure`](datataskpublisher/failure.md) — The kind of errors this publisher might publish.

### Creating a data task publisher

- [`init(request:session:)`](datataskpublisher/init(request_session_)~33db98.md) — Creates a data task publisher from the provided URL request and URL session.

### Inspecting data task properties

- [`request`](datataskpublisher/request.md) — The URL request performed by the data task associated with this publisher.
- [`session`](datataskpublisher/session.md) — The URL session that performs the data task associated with this publisher.

## Relationships

### Conforms To

- [`Publisher`](../../combine/publisher.md) — Declares that a type can transmit a sequence of values over time.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Performing tasks as a Combine Publisher

- [Processing URL session data task results with Combine](../processing-url-session-data-task-results-with-combine.md) — Use a chain of asynchronous operators to receive and process data fetched from a URL.
- [`dataTaskPublisher(for:)`](datataskpublisher(for_)-61v3e~d7a1b2.md) — Returns a publisher that wraps a URL session data task for a given URL request.
- [`dataTaskPublisher(for:)`](datataskpublisher(for_)-5kiir~12289a.md) — Returns a publisher that wraps a URL session data task for a given URL.
