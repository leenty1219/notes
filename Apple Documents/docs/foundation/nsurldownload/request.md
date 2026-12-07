---
title: "request"
path: /documentation/foundation/nsurldownload/request
url: https://developer.apple.com/documentation/foundation/nsurldownload/request
kind: property
module: Foundation
platforms: "macOS 10.2+"
---

# request

*Instance Property*

Returns the request that initiated the receiver’s download.

**Availability:** macOS 10.2+

```swift
var request: URLRequest { get }
```

## Return Value

The URL request that initiated the receiver’s download.

## See Also

### Getting download properties

- [`deletesFileUponFailure`](deletesfileuponfailure.md) — Returns whether the receiver deletes partially downloaded files when a download stops prematurely.
