---
title: "URLWithDataRepresentation:relativeToURL:"
path: /documentation/foundation/nsurl/urlwithdatarepresentation:relativetourl:
url: https://developer.apple.com/documentation/foundation/nsurl/urlwithdatarepresentation:relativetourl:
kind: method
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLWithDataRepresentation:relativeToURL:

*Type Method*

Initializes and returns a newly created NSURL using the contents of the given data, relative to a base URL.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (NSURL *) URLWithDataRepresentation:(NSData *) data relativeToURL:(NSURL *) baseURL;
```

## Discussion

If the data representation is not a legal URL string as ASCII bytes, the URL object may not behave as expected.

## See Also

### Creating a URL object

- [`URLWithString:`](urlwithstring_~4ea8c7.md) — Creates and returns an NSURL object initialized with a provided URL string.
- [`init(string:)`](init(string_)~61b880.md) — Initializes an NSURL object with a provided URL string.
- [`URLWithString:encodingInvalidCharacters:`](urlwithstring_encodinginvalidcharacters_~94a4b1.md) — Creates and returns an instance from the provided string, optionally IDNA- and percent-encoding any invalid characters.
- [`init(string:encodingInvalidCharacters:)`](init(string_encodinginvalidcharacters_)~f15d0d.md) — Creates an instance from the provided string, optionally IDNA- and percent-encoding any invalid characters.
- [`URLWithString:relativeToURL:`](urlwithstring_relativetourl_~3dbfb4.md) — Creates and returns an NSURL object initialized with a base URL and a relative string.
- [`init(string:relativeTo:)`](init(string_relativeto_)~93cfde.md) — Initializes an NSURL object with a base URL and a relative string.
- [`fileURL(withPath:isDirectory:)`](fileurl(withpath_isdirectory_)~66d88c.md) — Initializes and returns a newly created NSURL object as a file URL with a specified path.
- [`init(fileURLWithPath:isDirectory:)`](init(fileurlwithpath_isdirectory_)~a9cd6e.md) — Initializes a newly created NSURL referencing the local file or directory at `path`.
- [`fileURL(withPath:relativeTo:)`](fileurl(withpath_relativeto_)~f9a848.md) — Initializes and returns a newly created file NSURL referencing the local file or directory at path, relative to a base URL.
- [`init(fileURLWithPath:relativeTo:)`](init(fileurlwithpath_relativeto_)~74eef8.md) — Initializes a newly created file NSURL referencing the local file or directory at path, relative to a base URL.
- [`fileURL(withPath:isDirectory:relativeTo:)`](fileurl(withpath_isdirectory_relativeto_)~931e12.md) — Initializes and returns a newly created file NSURL referencing the local file or directory at path, relative to a base URL.
- [`init(fileURLWithPath:isDirectory:relativeTo:)`](init(fileurlwithpath_isdirectory_relativeto_)~d46a95.md) — Initializes a newly created file NSURL referencing the local file or directory at path, relative to a base URL.
- [`fileURL(withPath:)`](fileurl(withpath_)~e69fcf.md) — Initializes and returns a newly created NSURL object as a file URL with a specified path.
- [`init(fileURLWithPath:)`](init(fileurlwithpath_)~f08a56.md) — Initializes a newly created NSURL referencing the local file or directory at `path`.
- [`fileURL(withPathComponents:)`](fileurl(withpathcomponents_)~f48d54.md) — Initializes and returns a newly created NSURL object as a file URL with specified path components.
