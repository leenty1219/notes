---
title: "webScriptName(forKey:)"
path: /documentation/objectivec/nsobject-swift.class/webscriptname(forkey:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/webscriptname(forkey:)
kind: method
module: Objective-C Runtime
platforms: "macOS 10.4+"
---

# webScriptName(forKey:)

*Type Method*

Returns the scripting environment name for an attribute specified by a key.

**Availability:** macOS 10.4+

```swift
class func webScriptName(forKey name: UnsafePointer<CChar>!) -> String!
```

## Parameters

- `name`: The name of the attribute.

## Return Value

The name used to represent the attribute in the scripting environment.

## See Also

### Getting attributes

- [`webScriptName(for:)`](webscriptname(for_)~c89920.md) — Returns the scripting environment name for a selector.
- [`isSelectorExcluded(fromWebScript:)`](isselectorexcluded(fromwebscript_)~93f1c6.md) — Returns whether a selector should be hidden from the scripting environment.
- [`isKeyExcluded(fromWebScript:)`](iskeyexcluded(fromwebscript_)~be0807.md) — Returns whether a key should be hidden from the scripting environment.
