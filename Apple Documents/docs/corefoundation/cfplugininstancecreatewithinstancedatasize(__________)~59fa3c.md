---
title: "CFPlugInInstanceCreateWithInstanceDataSize(_:_:_:_:_:)"
path: /documentation/corefoundation/cfplugininstancecreatewithinstancedatasize(_:_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfplugininstancecreatewithinstancedatasize(_:_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+ (deprecated 27.0), iPadOS 2.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.0+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)"
---

# CFPlugInInstanceCreateWithInstanceDataSize(_:_:_:_:_:)

*Function*

Not recommended.

**Availability:** iOS 2.0+ (deprecated 27.0), iPadOS 2.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.0+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)

```swift
func CFPlugInInstanceCreateWithInstanceDataSize(_ allocator: CFAllocator!, _ instanceDataSize: CFIndex, _ deallocateInstanceFunction: CFPlugInInstanceDeallocateInstanceDataFunction!, _ factoryName: CFString!, _ getInterfaceFunction: CFPlugInInstanceGetInterfaceFunction!) -> CFPlugInInstance!
```

## See Also

### Deprecated

- [`CFPlugInInstanceGetFactoryName(_:)`](cfplugininstancegetfactoryname(__)~b33e4f.md) — Not recommended. *(deprecated)*
- [`CFPlugInInstanceGetInstanceData(_:)`](cfplugininstancegetinstancedata(__)~ea7193.md) — Not recommended. *(deprecated)*
- [`CFPlugInInstanceGetInterfaceFunctionTable(_:_:_:)`](cfplugininstancegetinterfacefunctiontable(______)~f821f9.md) — Not recommended. *(deprecated)*
- [`CFPlugInInstanceGetTypeID()`](cfplugininstancegettypeid().md) — Not recommended. *(deprecated)*
