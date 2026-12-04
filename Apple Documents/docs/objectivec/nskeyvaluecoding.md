---
title: "NSKeyValueCoding"
path: /documentation/objectivec/nskeyvaluecoding
url: https://developer.apple.com/documentation/objectivec/nskeyvaluecoding
kind: collectionGroup
module: Objective-C Runtime
---

# NSKeyValueCoding

*API Collection*

A mechanism by which you can access the properties of an object indirectly by name or key.

## Overview

The basic methods for accessing an object’s values are [`setValue(_:forKey:)`](nsobject-swift.class/setvalue(__forkey_)~d0d7c8.md), which sets the value for the property identified by the specified key, and [`value(forKey:)`](nsobject-swift.class/value(forkey_)~1e7783.md), which returns the value for the property identified by the specified key. Thus, all of an object’s properties can be accessed in a consistent manner.

The default implementation relies on the accessor methods normally implemented by objects (or to access instance variables directly if need be).

## Topics

### Getting Values

- [`value(forKey:)`](nsobject-swift.class/value(forkey_)~1e7783.md) — Returns the value for the property identified by a given key.
- [`value(forKeyPath:)`](nsobject-swift.class/value(forkeypath_)~9103f5.md) — Returns the value for the derived property identified by a given key path.
- [`dictionaryWithValues(forKeys:)`](nsobject-swift.class/dictionarywithvalues(forkeys_)~21d860.md) — Returns a dictionary containing the property values identified by each of the keys in a given array.
- [`value(forUndefinedKey:)`](nsobject-swift.class/value(forundefinedkey_)~92f64a.md) — Invoked by [`value(forKey:)`](nsobject-swift.class/value(forkey_)~1e7783.md) when it finds no property corresponding to a given key.
- [`mutableArrayValue(forKey:)`](nsobject-swift.class/mutablearrayvalue(forkey_)~84d523.md) — Returns a mutable array proxy that provides read-write access to an ordered to-many relationship specified by a given key.
- [`mutableArrayValue(forKeyPath:)`](nsobject-swift.class/mutablearrayvalue(forkeypath_)~47ca31.md) — Returns a mutable array that provides read-write access to the ordered to-many relationship specified by a given key path.
- [`mutableSetValue(forKey:)`](nsobject-swift.class/mutablesetvalue(forkey_)~2a9de6.md) — Returns a mutable set proxy that provides read-write access to the unordered to-many relationship specified by a given key.
- [`mutableSetValue(forKeyPath:)`](nsobject-swift.class/mutablesetvalue(forkeypath_)~f426a0.md) — Returns a mutable set that provides read-write access to the unordered to-many relationship specified by a given key path.
- [`mutableOrderedSetValue(forKey:)`](nsobject-swift.class/mutableorderedsetvalue(forkey_)~a24ea8.md) — Returns a mutable ordered set that provides read-write access to the uniquing ordered to-many relationship specified by a given key.
- [`mutableOrderedSetValue(forKeyPath:)`](nsobject-swift.class/mutableorderedsetvalue(forkeypath_)~708bf3.md) — Returns a mutable ordered set that provides read-write access to the uniquing ordered to-many relationship specified by a given key path.

### Setting Values

- [`setValue(_:forKeyPath:)`](nsobject-swift.class/setvalue(__forkeypath_)~29e1fc.md) — Sets the value for the property identified by a given key path to a given value.
- [`setValuesForKeys(_:)`](nsobject-swift.class/setvaluesforkeys(__)~8a1a7f.md) — Sets properties of the receiver with values from a given dictionary, using its keys to identify the properties.
- [`setNilValueForKey(_:)`](nsobject-swift.class/setnilvalueforkey(__)~cfe33f.md) — Invoked by [`setValue(_:forKey:)`](nsobject-swift.class/setvalue(__forkey_)~d0d7c8.md) when it’s given a `nil` value for a scalar value (such as an `int` or `float`).
- [`setValue(_:forKey:)`](nsobject-swift.class/setvalue(__forkey_)~d0d7c8.md) — Sets the property of the receiver specified by a given key to a given value.
- [`setValue(_:forUndefinedKey:)`](nsobject-swift.class/setvalue(__forundefinedkey_)~07e6b7.md) — Invoked by [`setValue(_:forKey:)`](nsobject-swift.class/setvalue(__forkey_)~d0d7c8.md) when it finds no property for a given key.

### Changing Default Behavior

- [`accessInstanceVariablesDirectly`](nsobject-swift.class/accessinstancevariablesdirectly.md) — Returns a Boolean value that indicates whether the key-value coding methods should access the corresponding instance variable directly on finding no accessor method for a property.

### Validation

- [`validateValue(_:forKey:)`](nsobject-swift.class/validatevalue(__forkey_)~6b00e3.md) — Indicates whether the value specified by a given pointer is valid, or can be made valid, for the property identified by a given key.
- [`validateValue(_:forKeyPath:)`](nsobject-swift.class/validatevalue(__forkeypath_)~6d91e6.md) — Indicates whether the value specified by a given pointer is not valid for a given key path relative to the receiver.

### Deprecated Methods

- [`useStoredAccessor()`](nsobject-swift.class/usestoredaccessor().md) — Returns `true` if the stored value methods [`storedValue(forKey:)`](nsobject-swift.class/storedvalue(forkey_)~c5b3a1.md) and [`takeStoredValue(_:forKey:)`](nsobject-swift.class/takestoredvalue(__forkey_)~d7edf0.md) should use private acc... *(deprecated)*
- [`handleQuery(withUnboundKey:)`](nsobject-swift.class/handlequery(withunboundkey_)~990a31.md) — Invoked by [`value(forKey:)`](nsobject-swift.class/value(forkey_)~1e7783.md) when it finds no property corresponding to `key`. *(deprecated)*
- [`handleTakeValue(_:forUnboundKey:)`](nsobject-swift.class/handletakevalue(__forunboundkey_)~5bda10.md) — Invoked by [`takeValue(_:forKey:)`](nsobject-swift.class/takevalue(__forkey_)~2f769b.md) when it finds no property binding for `key`. *(deprecated)*
- [`storedValue(forKey:)`](nsobject-swift.class/storedvalue(forkey_)~c5b3a1.md) — Returns the property identified by a given key. *(deprecated)*
- [`takeStoredValue(_:forKey:)`](nsobject-swift.class/takestoredvalue(__forkey_)~d7edf0.md) — Sets the value of the property identified by a given key. *(deprecated)*
- [`takeValues(from:)`](nsobject-swift.class/takevalues(from_)~09a370.md) — Sets properties of the receiver with values from a given dictionary, using its keys to identify the properties *(deprecated)*
- [`takeValue(_:forKeyPath:)`](nsobject-swift.class/takevalue(__forkeypath_)~2abbbd.md) — Sets the value for the property identified by `keyPath` to `value`. *(deprecated)*
- [`takeValue(_:forKey:)`](nsobject-swift.class/takevalue(__forkey_)~2f769b.md) — Sets the value for the property identified by `key` to `value`. *(deprecated)*
- [`unableToSetNil(forKey:)`](nsobject-swift.class/unabletosetnil(forkey_)~ec4e26.md) — Invoked if `key` is represented by a scalar attribute. *(deprecated)*
- [`values(forKeys:)`](nsobject-swift.class/values(forkeys_)~fa5975.md) — Returns a dictionary containing as keys the property names in `keys`, with corresponding values being the corresponding property values. *(deprecated)*

### Constants

- [Key Value Coding Exception Names](key-value-coding-exception-names.md) — This constant defines the name of an exception raised when a key value coding operation fails.
- [NSUndefinedKeyException userInfo Keys](nsundefinedkeyexception-userinfo-keys.md) — These constants are keys into an `NSUndefinedKeyException` `userInfo` dictionary
- [`NSKeyValueOperator`](../foundation/nskeyvalueoperator.md) — These constants define the available array operators. See [Using Collection Operators](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/KeyValueCoding/CollectionOperators.html) for more information.
- [`NSKeyValueValidationError`](../foundation/nskeyvaluevalidationerror-swift.var.md) — A key-value coding validation error.

## See Also

### Related Documentation

- [Key-Value Coding Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/KeyValueCoding/index.html#//apple_ref/doc/uid/10000107i)

### Key-Value Coding

- [NSKeyValueBindingCreation](nskeyvaluebindingcreation.md) — A set of methods that you can use to create and remove bindings between view objects and controllers, or between controllers and model objects.
- [NSScriptKeyValueCoding](nsscriptkeyvaluecoding.md) — A collection of methods that provide additional capabilities for working with key-value coding.
- [NSScriptKeyValueCoding Exception Names](nsscriptkeyvaluecoding-exception-names.md) — Exceptions raised by key-value coding methods.
