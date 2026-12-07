---
title: "init(configuration:)"
path: /documentation/foundation/urlsession/init(configuration:)
url: https://developer.apple.com/documentation/foundation/urlsession/init(configuration:)
kind: init
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(configuration:)

*Initializer*

Creates a session with the specified session configuration.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(configuration: URLSessionConfiguration)
```

## Parameters

- `configuration`: A configuration object that specifies certain behaviors, such as caching policies, timeouts, proxies, pipelining, TLS versions to support, cookie policies, credential storage, and so on.

  See [`URLSessionConfiguration`](../urlsessionconfiguration.md) for more information.

## Discussion

Calling this method is equivalent to calling [`init(configuration:delegate:delegateQueue:)`](init(configuration_delegate_delegatequeue_)~4f8aca.md) with a `nil` delegate and queue.

## See Also

### Creating a session

- [`init(configuration:delegate:delegateQueue:)`](init(configuration_delegate_delegatequeue_)~4f8aca.md) — Creates a session with the specified session configuration, delegate, and operation queue.
- [`URLSessionConfiguration`](../urlsessionconfiguration.md) — A configuration object that defines behavior and policies for a URL session.
- [`configuration`](configuration.md) — A copy of the configuration object for this session.
