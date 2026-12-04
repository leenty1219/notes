---
title: "CFPlugInInstanceGetInterfaceFunctionTable(_:_:_:)"
path: /documentation/corefoundation/cfplugininstancegetinterfacefunctiontable(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfplugininstancegetinterfacefunctiontable(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+ (deprecated 27.0), iPadOS 2.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.0+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)"
---

# CFPlugInInstanceGetInterfaceFunctionTable(_:_:_:)

*Function*

Not recommended.

**Availability:** iOS 2.0+ (deprecated 27.0), iPadOS 2.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.0+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)

```swift
func CFPlugInInstanceGetInterfaceFunctionTable(_ instance: CFPlugInInstance!, _ interfaceName: CFString!, _ ftbl: UnsafeMutablePointer<UnsafeMutableRawPointer?>!) -> Bool
```

## See Also

### Deprecated

- [`CFPlugInInstanceCreateWithInstanceDataSize(_:_:_:_:_:)`](cfplugininstancecreatewithinstancedatasize(__________)~59fa3c.md) — Not recommended. *(deprecated)*
- [`CFPlugInInstanceGetFactoryName(_:)`](cfplugininstancegetfactoryname(__)~b33e4f.md) — Not recommended. *(deprecated)*
- [`CFPlugInInstanceGetInstanceData(_:)`](cfplugininstancegetinstancedata(__)~ea7193.md) — Not recommended. *(deprecated)*
- [`CFPlugInInstanceGetTypeID()`](cfplugininstancegettypeid().md) — Not recommended. *(deprecated)*
