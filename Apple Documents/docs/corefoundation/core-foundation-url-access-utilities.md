---
title: "Core Foundation URL Access Utilities"
path: /documentation/corefoundation/core-foundation-url-access-utilities
url: https://developer.apple.com/documentation/corefoundation/core-foundation-url-access-utilities
kind: collectionGroup
module: Core Foundation
---

# Core Foundation URL Access Utilities

*API Collection*

## Overview

Core Foundation URL Access Utilities give you convenient system-independent methods of creating, reading, updating, or deleting a URL resource.

Given a [`CFURL`](cfurl.md) object that holds either a file or http URL, you can read the resource’s data with the [`CFURLCreateDataAndPropertiesFromResource(_:_:_:_:_:_:)`](cfurlcreatedataandpropertiesfromresource(____________)~d1f029.md) function. You can write data to the URL resource, possibly creating a new file, with the [`CFURLWriteDataAndPropertiesToResource(_:_:_:_:)`](cfurlwritedataandpropertiestoresource(________)~bfb25b.md) function. Finally, you can destroy, or delete, the resource pointed to by the URL with the [`CFURLDestroyResource(_:_:)`](cfurldestroyresource(____)~6abb35.md) function.

## Topics

### Core Foundation URL Access Utilities Miscellaneous Functions

- [`CFURLCreateDataAndPropertiesFromResource(_:_:_:_:_:_:)`](cfurlcreatedataandpropertiesfromresource(____________)~d1f029.md) — Loads the data and properties referred to by a given URL. *(deprecated)*
- [`CFURLCreatePropertyFromResource(_:_:_:_:)`](cfurlcreatepropertyfromresource(________)~6bb034.md) — Returns a given property specified by a given URL and property string. *(deprecated)*
- [`CFURLDestroyResource(_:_:)`](cfurldestroyresource(____)~6abb35.md) — Destroys a resource indicated by a given URL. *(deprecated)*
- [`CFURLWriteDataAndPropertiesToResource(_:_:_:_:)`](cfurlwritedataandpropertiestoresource(________)~bfb25b.md) — Writes the given data and properties to a given URL. *(deprecated)*

### Constants

- [`CFURLError`](cfurlerror.md) — `CFURL` error codes. *(deprecated)*
- [File URL Properties](file-url-properties.md) — Properties for file URL resources.
- [HTTP URL Properties](http-url-properties.md) — Properties for HTTP URL resources.

## See Also

### Utilities

- [Base Utilities](base-utilities.md)
- [Byte-Order Utilities](byte-order-utilities.md)
- [Preferences Utilities](preferences-utilities.md)
- [Socket Name Server Utilities](socket-name-server-utilities.md)
- [Time Utilities](time-utilities.md)
