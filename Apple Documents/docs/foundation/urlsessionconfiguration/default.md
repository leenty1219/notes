---
title: "default"
path: /documentation/foundation/urlsessionconfiguration/default
url: https://developer.apple.com/documentation/foundation/urlsessionconfiguration/default
kind: property
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# default

*Type Property*

A default session configuration object.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var `default`: URLSessionConfiguration { get }
```

## Discussion

The default session configuration uses a persistent disk-based cache (except when the result is downloaded to a file) and stores credentials in the user’s keychain. It also stores cookies (by default) in the same shared cookie store as the [`NSURLConnection`](../nsurlconnection.md) and [`NSURLDownload`](../nsurldownload.md) classes.

> **Note**
>
>  If you’re porting code based on the [`NSURLConnection`](../nsurlconnection.md) class, use this method to obtain an initial configuration object and then customize that object as needed.

Modifying the returned session configuration object does *not* affect any configuration objects returned by future calls to this method, and does not change the default behavior for existing sessions. It is therefore always safe to use the returned object as a starting point for additional customization.

## See Also

### Related Documentation

- [Fetching website data into memory](../fetching-website-data-into-memory.md) — Receive data directly into memory by creating a data task from a URL session.

### Creating a session configuration object

- [`ephemeral`](ephemeral.md) — A session configuration that uses no persistent storage for caches, cookies, or credentials.
- [`background(withIdentifier:)`](background(withidentifier_)~16a9fd.md) — Creates a session configuration object that allows HTTP and HTTPS uploads or downloads to be performed in the background.
- [`init()`](init().md) — Creates an empty session configuration. *(deprecated)*
- [`new()`](new().md) — Creates an empty session configuration. *(deprecated)*
