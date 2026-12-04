---
title: "objectForWebScript"
path: /documentation/objectivec/nsobject-swift.class/objectforwebscript
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/objectforwebscript
kind: property
module: Objective-C Runtime
platforms: "macOS"
---

# objectForWebScript

*Instance Property*

Returns an object that exposes the plug-in’s scripting interface.

**Availability:** macOS

```swift
var objectForWebScript: Any! { get }
```

## Return Value

An object representing the plug-in’s scripting interface.

## Discussion

The methods of the object are exposed to the script environment. Messages sent to the returned object will be invoked in the scripting environment. See the WebScripting Protocol Reference informal protocol for more details.
