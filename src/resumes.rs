use uuid::Uuid;
use ormlite::Model;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Institution {
    id: Uuid,
    fafsacode: u64,
    name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContactInfo {
    id: Uuid,
    key: String,
    value: String,
    version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resume {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Applicant {
    id: Uuid,
    contact_info: Vec<ContactInfo>,
    first_name: String,
    last_name: String,

}

pub struct Degree {
    id: Uuid,
    name: String,
    
}

pub struct Course {
    id: Uuid,
    name: String,
    field: String,
}

pub struct CourseInstance {
    id: Uuid,
    grade: String,
    /// unix epoch of when the course was completed.   
    /// the end of the term will be the value in most cases. 
    date: u64,
    /// the instructor that taught the course to this particular student, by name, this may not be available information, but could be helpful.
    instructor: Option<String>,
    /// may not be available from transcript, but could be really helpful in determining the value of the course.
    syllabus: Option<String>,
}

struct DegreeAward {
    id: Uuid,
    degrees: Vec<Degree>,
    /// unix epoch of when the degree was conferred.
    conferal: u64,
    courses: Vec<Course>,
}