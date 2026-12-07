---
title: "nw_endpoint_t"
path: /documentation/network/nw_endpoint_t
url: https://developer.apple.com/documentation/network/nw_endpoint_t
kind: typealias
module: Network
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+"
---

# nw_endpoint_t

*Type Alias*

A local or remote endpoint in a network connection.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+

```swift
typealias nw_endpoint_t = any OS_nw_endpoint
```

## Topics

### Endpoint Types

- [`nw_endpoint_type_t`](nw_endpoint_type_t.md) — The type of a network endpoint, such as a host or a service.
- [`nw_endpoint_get_type(_:)`](nw_endpoint_get_type(__)~13aedb.md) — Accesses the type of a endpoint.

### Host Endpoints

- [`nw_endpoint_create_host(_:_:)`](nw_endpoint_create_host(____)~8d32ac.md) — Creates a network endpoint with a hostname and port, where the hostname may be interpreted as an IP address.
- [`nw_endpoint_get_hostname(_:)`](nw_endpoint_get_hostname(__)~3d4b30.md) — Accesses the hostname stored in an endpoint.
- [`nw_endpoint_get_port(_:)`](nw_endpoint_get_port(__)~066cc9.md) — Accesses the port stored in an endpoint, in host-byte order.
- [`nw_endpoint_copy_port_string(_:)`](nw_endpoint_copy_port_string(__)~55bce4.md) — Copies the port of an endpoint as a string.

### Address Endpoints

- [`nw_endpoint_create_address(_:)`](nw_endpoint_create_address(__)~fb7a9f.md) — Creates a network endpoint with an address structure.
- [`nw_endpoint_get_address(_:)`](nw_endpoint_get_address(__)~095ac3.md) — Accesses the address structure stored in an address endpoint.
- [`nw_endpoint_copy_address_string(_:)`](nw_endpoint_copy_address_string(__)~b6dcc1.md) — Copies the address of an endpoint as a string.
- [`nw_endpoint_copy_port_string(_:)`](nw_endpoint_copy_port_string(__)~55bce4.md) — Copies the port of an endpoint as a string.

### Bonjour Service Endpoints

- [`nw_endpoint_create_bonjour_service(_:_:_:)`](nw_endpoint_create_bonjour_service(______)~691999.md) — Creates a network endpoint with a Bonjour service name, type, and domain.
- [`nw_endpoint_get_bonjour_service_name(_:)`](nw_endpoint_get_bonjour_service_name(__)~31c95f.md) — Accesses the Bonjour service name stored in an endpoint.
- [`nw_endpoint_get_bonjour_service_type(_:)`](nw_endpoint_get_bonjour_service_type(__)~2d38ec.md) — Accesses the Bonjour service type stored in an endpoint.
- [`nw_endpoint_get_bonjour_service_domain(_:)`](nw_endpoint_get_bonjour_service_domain(__)~4460fe.md) — Accesses the Bonjour service domain stored in an endpoint.

### URL Endpoints

- [`nw_endpoint_create_url(_:)`](nw_endpoint_create_url(__)~82a095.md) — Creates a network endpoint with a URL string.
- [`nw_endpoint_get_url(_:)`](nw_endpoint_get_url(__)~520a1c.md) — Accesses the URL string stored in an endpoint.
