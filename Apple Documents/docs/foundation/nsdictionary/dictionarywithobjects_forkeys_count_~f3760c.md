---
title: "dictionaryWithObjects:forKeys:count:"
path: /documentation/foundation/nsdictionary/dictionarywithobjects:forkeys:count:
url: https://developer.apple.com/documentation/foundation/nsdictionary/dictionarywithobjects:forkeys:count:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dictionaryWithObjects:forKeys:count:

*Type Method*

Creates a dictionary containing a specified number of objects from a C array.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) dictionaryWithObjects:(ObjectType const[]) objects forKeys:(id<NSCopying> const[]) keys count:(NSUInteger) cnt;
```

## Parameters

- `objects`: A C array of values for the new dictionary.
- `keys`: A C array of keys for the new dictionary. Each key is copied (using [`copy(with:)`](../nscopying/copy(with_)~ded7d4.md); keys must conform to the `NSCopying` protocol), and the copy is added to the new dictionary.
- `cnt`: The number of elements to use from the `keys` and `objects` arrays. `cnt` must not exceed the number of elements in `objects` or `keys`.

## Discussion

This method steps through the `objects` and `keys` arrays, creating entries in the new dictionary as it goes. An `NSInvalidArgumentException` is raised if a key or value object is `nil`.

The following code fragment illustrates how to create a dictionary that associates the alphabetic characters with their ASCII values:

```objc
static const NSInteger N_ENTRIES = 26;
NSDictionary *asciiDict;
NSString *keyArray[N_ENTRIES];
NSNumber *valueArray[N_ENTRIES];
NSInteger i;
 
for (i = 0; i < N_ENTRIES; i++) {
 
    char charValue = 'a' + i;
    keyArray[i] = [NSString stringWithFormat:@"%c", charValue];
    valueArray[i] = [NSNumber numberWithChar:charValue];
}
 
asciiDict = [NSDictionary dictionaryWithObjects:(id *)valueArray
                          forKeys:(id *)keyArray count:N_ENTRIES];
```

## See Also

### Creating a Dictionary from Objects and Keys

- [`dictionaryWithObjects:forKeys:`](dictionarywithobjects_forkeys_~6e93a8.md) — Creates a dictionary containing entries constructed from the contents of an array of keys and an array of values.
- [`init(objects:forKeys:)`](init(objects_forkeys_)~32f631.md) — Initializes a newly allocated dictionary with key-value pairs constructed from the provided arrays of keys and objects.
- [`init(objects:forKeys:count:)`](init(objects_forkeys_count_)~829050.md) — Initializes a newly allocated dictionary with the specified number of key-value pairs constructed from the provided C arrays of keys and objects.
- [`dictionaryWithObjectsAndKeys:`](dictionarywithobjectsandkeys_~f114cd.md) — Creates a dictionary containing entries constructed from the specified set of values and keys.
- [`initWithObjectsAndKeys:`](initwithobjectsandkeys_~f504b5.md) — Initializes a newly allocated dictionary with entries constructed from the specified set of values and keys.
- [`init(object:forKey:)`](init(object_forkey_)~935c27.md) — Creates a dictionary containing a given key and value.
