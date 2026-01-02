# Recruiter Specifications

```rust
struct Organization {
    id @0 :Uuid;
    name @1 :Text;
    cities @2 :List(City);
    industries @3 :List(Industry);
}

struct City {
    id @0 :Uuid;
    name @1 :Uuid;
    province @2 :Uuid;
    country @3 :Uuid;
    # Zip/Postal code
    postal @4 :UInt64;
}

struct Recruiter {
    id @0 :Uuid;
    name @1 :Text;
    industries :List(Industry);
    cities :List(City);
}

struct Industry {
    id @0 :Uuid;
    name @1 :Text;
    # Parent Industry (for specialization)
    parent @2 :Uuid;
    children @3 :List(Uuid);
}
```