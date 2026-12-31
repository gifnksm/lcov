//! A reader of [LCOV records].
//!
//! The [`Reader`] structure reads LCOV records from arbitrary buffered reader.
//! Blank lines are ignored.
//!
//! If you want to create a reader which reads an LCOV tracefile, you can use
//! [`open_file`] function.
//!
//! [LCOV records]: ../enum.Record.html
//! [`Reader`]: struct.Reader.html
//! [`open_file`]: ../fn.open_file.html
use std::{
    fs::File,
    io::{self, BufRead, BufReader, Lines},
    path::Path,
};

use super::record::{ParseRecordError, Record};

/// Reading an LCOV records from a buffered reader.
#[derive(Debug)]
pub struct Reader<B> {
    lines: Lines<B>,
    line: u32,
}

impl<B> Reader<B> {
    /// Creates a new `Reader`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use std::{fs::File, io::BufReader};
    ///
    /// use lcov::Reader;
    ///
    /// # fn foo() -> Result<(), Box<dyn std::error::Error>> {
    /// let input = "\
    /// TN:test_name
    /// SF:/path/to/source/file.rs
    /// DA:1,2
    /// DA:3,0
    /// DA:5,6
    /// LF:3
    /// LH:2
    /// end_of_record
    /// ";
    ///
    /// let reader = Reader::new(input.as_bytes());
    /// # Ok(())
    /// # }
    /// # fn main() {}
    /// ```
    pub fn new(buf: B) -> Self
    where
        B: BufRead,
    {
        Reader {
            lines: buf.lines(),
            line: 0,
        }
    }
}

impl Reader<BufReader<File>> {
    /// Opens an LCOV tracefile.
    ///
    /// # Errors
    ///
    /// Returns an I/O error if the file at `path` cannot be opened. Errors encountered
    /// while reading or parsing records are yielded by the iterator.
    ///
    /// # Example
    ///
    /// ```rust
    /// use lcov::Reader;
    /// #
    /// # fn foo() -> Result<(), Box<dyn std::error::Error>> {
    /// let reader = Reader::open_file("report.info")?;
    /// # Ok(())
    /// # }
    /// # fn main() {}
    /// ```
    pub fn open_file<P>(path: P) -> Result<Self, io::Error>
    where
        P: AsRef<Path>,
    {
        Ok(Reader::new(BufReader::new(File::open(path)?)))
    }
}

/// All possible errors that can occur when reading LCOV tracefile.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// An error indicating that I/O operation failed.
    ///
    /// This error occurs when the underlying reader returns an error.
    #[error("{}", _0)]
    Io(#[from] io::Error),

    /// An error indicating that record parsing failed.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use matches::assert_matches;
    /// # fn main() {
    /// use lcov::{Reader, reader::Error as ReadError, record::ParseRecordError};
    /// let mut reader = Reader::new("FOO:1,2".as_bytes());
    /// assert_matches!(
    ///     reader.next(),
    ///     Some(Err(ReadError::ParseRecord(
    ///         1,
    ///         ParseRecordError::UnknownRecord
    ///     )))
    /// );
    /// # }
    /// ```
    #[error("invalid record syntax at line {}: {}", _0, _1)]
    ParseRecord(u32, #[source] ParseRecordError),
}

impl<B> Iterator for Reader<B>
where
    B: BufRead,
{
    type Item = Result<Record, Error>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let line = match self.lines.next()? {
                Ok(line) => line,
                Err(error) => return Some(Err(Error::Io(error))),
            };
            self.line += 1;
            if line.trim().is_empty() {
                continue;
            }
            return Some(
                line.parse()
                    .map_err(|error| Error::ParseRecord(self.line, error)),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_blank_lines() {
        let input = "\nTN:test\n \t\r\nSF:foo.c\nend_of_record\n\n";
        let records = Reader::new(input.as_bytes())
            .collect::<Result<Vec<_>, _>>()
            .unwrap();

        assert_eq!(
            records,
            vec![
                Record::TestName {
                    name: "test".into()
                },
                Record::SourceFile {
                    path: "foo.c".into()
                },
                Record::EndOfRecord,
            ]
        );
    }

    #[test]
    fn blank_lines_do_not_break_line_numbers() {
        let mut reader = Reader::new("\n \nFOO:1,2".as_bytes());

        assert!(matches!(
            reader.next(),
            Some(Err(Error::ParseRecord(3, ParseRecordError::UnknownRecord)))
        ));
    }
}
