---
title: "candidates(_:)"
path: /documentation/objectivec/nsobject-swift.class/candidates(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/candidates(_:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# candidates(_:)

*Instance Method*

Returns an array of candidates.

**Availability:** macOS

```swift
func candidates(_ sender: Any!) -> [Any]!
```

## Parameters

- `sender`: The client object requesting the candidates.

## Return Value

An array of candidates. The returned array should be an autoreleased object.

## Discussion

An input method should look up its currently composed string and return a list of candidate strings that the composed string might map to.
