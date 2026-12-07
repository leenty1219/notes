---
title: "CFURLEnumeratorResult.directoryPostOrderSuccess"
path: /documentation/corefoundation/cfurlenumeratorresult/directorypostordersuccess
url: https://developer.apple.com/documentation/corefoundation/cfurlenumeratorresult/directorypostordersuccess
kind: case
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFURLEnumeratorResult.directoryPostOrderSuccess

*Case*

The recursive post-order enumerator returned the URL for a directory after having returned the URLs for all of the directory’s descendents.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case directoryPostOrderSuccess
```

## See Also

### Constants

- [`CFURLEnumeratorResult.success`](success.md) — The enumerator was advanced successfully and returned a valid URL.
- [`CFURLEnumeratorResult.end`](end.md) — The enumeration is complete.
- [`CFURLEnumeratorResult.error`](error.md) — An error occurred during enumeration. The `error` parameter of the function is populated with error information.
