---
title: "classCode"
path: /documentation/objectivec/nsobject-swift.class/classcode
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/classcode
kind: property
module: Objective-C Runtime
platforms: "Mac Catalyst, macOS"
---

# classCode

*Instance Property*

The receiver’s Apple event type code, as stored in the `NSScriptClassDescription` object for the object’s class.

**Availability:** Mac Catalyst, macOS

```swift
var classCode: FourCharCode { get }
```

## Discussion

This property is used by Cocoa’s scripting support classes.

## See Also

### Scripting

- [`className`](classname.md) — A string containing the name of the class.
- [`copyScriptingValue(_:forKey:withProperties:)`](copyscriptingvalue(__forkey_withproperties_)~8cf7fe.md) — Creates and returns one or more scripting objects to be inserted into the specified relationship by copying the passed-in value and setting the properties in the copied object or objects.
- [`newScriptingObject(of:forValueForKey:withContentsValue:properties:)`](newscriptingobject(of_forvalueforkey_withcontentsvalue_properties_)~39b3f5.md) — Creates and returns an instance of a scriptable class, setting its contents and properties, for insertion into the relationship identified by the key.
- [`scriptingProperties`](scriptingproperties.md) — An `NSString`-keyed dictionary of the receiver’s scriptable properties.
- [`scriptingValue(for:)`](scriptingvalue(for_)~e88ecf.md) — Given an object specifier, returns the specified object or objects in the receiving container.
