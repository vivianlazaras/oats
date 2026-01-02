# Proposal for OpenATS Resume format v0.0.1
All specifications are defined in capnp protocol language for ease of portability (view compat to JSON) and type specification.

## Basic User Identification:

```capnp
struct Uuid {
    high @0 :Uint64;
    low @1 :Uint64;
}

struct ContactInformation {
    # The identifier for the contact information instance not the user
    # Allows easier interop with relational database schemas
    id @0 :Uuid;
    # Key such as 'email','phone','address'
    key @1 :Text;
    # Such as phone number/email/address
    entry @2 :Text;
    # should be semvar used to indicate if this contact info is out of date.
    version @3 :Text;
}

struct User {
    id @0 :Uuid;
    first_name @1 :Text;
    last_name @2 :Text;
    # Should be append only
    contact :List(ContactInformation);
}

```


## Education
Education is a potential tool for automatically evaluating what skills an applicant is expected to have, a means of contacting prior recommenders, and a way to determine relevant tests that the user should take through this system to determine the skills they have.

```capnp

struct Course {
    id @0 :Uuid;
    name @1 :Text;

}

struct Degree {
    id @0 :Uuid;
    name @1 :Text;
    # Should be stored as Unix Epoch (easiest to pass around / localize)
    conferal @2 UInt64;
}

struct Institution {
    id @0 :Uuid;
    # The FAFSA ID, a stable identifier for the institution over time.
    fafsacode @1 :UInt64;
    name @2 :Text;
}

struct DegreeAward {
    university @0 :Institution;
    degrees @1 :List(Degree);
    courses @2 :List(Course);
}

```

## Resume
note to self, resumes should have a timestamp that can be used to provide proper context for it (in case universities/colleges/companies no longer exist)