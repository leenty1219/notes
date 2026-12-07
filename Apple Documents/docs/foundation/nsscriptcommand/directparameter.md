---
title: "directParameter"
path: /documentation/foundation/nsscriptcommand/directparameter
url: https://developer.apple.com/documentation/foundation/nsscriptcommand/directparameter
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# directParameter

*Instance Property*

Sets the object that corresponds to the direct parameter of the Apple event from which the receiver derives.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var directParameter: Any? { get set }
```

## Parameters

- `directParameter`: An object to be set as the direct parameter.

## Discussion

You don’t normally override this method.
