---
title: "scriptingProperties"
path: /documentation/objectivec/nsobject-swift.class/scriptingproperties
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/scriptingproperties
kind: property
module: Objective-C Runtime
platforms: "Mac Catalyst, macOS"
---

# scriptingProperties

*Instance Property*

An `NSString`-keyed dictionary of the receiver’s scriptable properties.

**Availability:** Mac Catalyst, macOS

```swift
var scriptingProperties: [String : Any]? { get set }
```

## Discussion

An `NSString`-keyed dictionary of the receiver’s scriptable properties, including all of those that are declared as Attributes and ToOneRelationships in the `.scriptSuite` property list entries for the class and its scripting superclasses, with the exception of ones keyed by “scriptingProperties.” Each key in the dictionary must be identical to the key for an Attribute or ToOneRelationship. The values of the dictionary must be Objective-C objects that are convertible to `NSAppleEventDescriptor` objects.

## See Also

### Scripting

- [`classCode`](classcode.md) — The receiver’s Apple event type code, as stored in the `NSScriptClassDescription` object for the object’s class.
- [`className`](classname.md) — A string containing the name of the class.
- [`copyScriptingValue(_:forKey:withProperties:)`](copyscriptingvalue(__forkey_withproperties_)~8cf7fe.md) — Creates and returns one or more scripting objects to be inserted into the specified relationship by copying the passed-in value and setting the properties in the copied object or objects.
- [`newScriptingObject(of:forValueForKey:withContentsValue:properties:)`](newscriptingobject(of_forvalueforkey_withcontentsvalue_properties_)~39b3f5.md) — Creates and returns an instance of a scriptable class, setting its contents and properties, for insertion into the relationship identified by the key.
- [`scriptingValue(for:)`](scriptingvalue(for_)~e88ecf.md) — Given an object specifier, returns the specified object or objects in the receiving container.
