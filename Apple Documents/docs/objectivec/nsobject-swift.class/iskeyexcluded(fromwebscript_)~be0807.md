---
title: "isKeyExcluded(fromWebScript:)"
path: /documentation/objectivec/nsobject-swift.class/iskeyexcluded(fromwebscript:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/iskeyexcluded(fromwebscript:)
kind: method
module: Objective-C Runtime
platforms: "macOS 10.4+"
---

# isKeyExcluded(fromWebScript:)

*Type Method*

Returns whether a key should be hidden from the scripting environment.

**Availability:** macOS 10.4+

```swift
class func isKeyExcluded(fromWebScript name: UnsafePointer<CChar>!) -> Bool
```

## Parameters

- `name`: The name of the attribute.

## Return Value

[`YES`](../yes.md) if the attribute specified by `name` should be hidden from the scripting environment; otherwise, [`NO`](../no.md).

## Discussion

The default value is [`YES`](../yes.md).

## See Also

### Getting attributes

- [`webScriptName(forKey:)`](webscriptname(forkey_)~718b83.md) — Returns the scripting environment name for an attribute specified by a key.
- [`webScriptName(for:)`](webscriptname(for_)~c89920.md) — Returns the scripting environment name for a selector.
- [`isSelectorExcluded(fromWebScript:)`](isselectorexcluded(fromwebscript_)~93f1c6.md) — Returns whether a selector should be hidden from the scripting environment.
