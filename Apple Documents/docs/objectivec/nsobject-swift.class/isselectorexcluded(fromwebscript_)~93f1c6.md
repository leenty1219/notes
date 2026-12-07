---
title: "isSelectorExcluded(fromWebScript:)"
path: /documentation/objectivec/nsobject-swift.class/isselectorexcluded(fromwebscript:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/isselectorexcluded(fromwebscript:)
kind: method
module: Objective-C Runtime
platforms: "macOS 10.4+"
---

# isSelectorExcluded(fromWebScript:)

*Type Method*

Returns whether a selector should be hidden from the scripting environment.

**Availability:** macOS 10.4+

```swift
class func isSelectorExcluded(fromWebScript selector: Selector!) -> Bool
```

## Parameters

- `selector`: The selector.

## Return Value

[`YES`](../yes.md) if the selector specified by `aSelector` should be hidden from the scripting environment; otherwise, [`NO`](../no.md).

## Discussion

Only methods with valid parameters and return types are exported to the WebKit JavaScript environment. The valid types are Objective-C objects and scalars. The default value is [`YES`](../yes.md).

## See Also

### Getting attributes

- [`webScriptName(forKey:)`](webscriptname(forkey_)~718b83.md) — Returns the scripting environment name for an attribute specified by a key.
- [`webScriptName(for:)`](webscriptname(for_)~c89920.md) — Returns the scripting environment name for a selector.
- [`isKeyExcluded(fromWebScript:)`](iskeyexcluded(fromwebscript_)~be0807.md) — Returns whether a key should be hidden from the scripting environment.
