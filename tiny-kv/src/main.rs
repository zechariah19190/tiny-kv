use std::fs::OpenOptions;


#[derive(Debug, Clone, Copy)]
struct LogPointer {
    offset: u64,
    len: u64,
}

pub struct KvStore {
    writer: BufWriter<File>,
    reader: BufReader<File>,
    index: HashMap<Vec<u8>, LogPointer>
    write_pos: u64,
}



impl KvStore {
    // Opens log. Creates a new one if it does not exist.
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {

        let writer_file = OpenOptions::new()
            .read(true)
            .append(true)
            .create(true) // create if doesn't exist 
            .open(&path)?;

        let reader_file = File::open(&path)?;
        let mut reader = BufReader::new(reader_file);


        let index = HashMap::new();
        let mut pos = 0;
        let file_len = reader.get_ref().metadata()?.len();


        // Replay the log from byte 0 to rebuild the HashMap
        while pos < file_len {

            reader.seek(SeekFrom::Start(pos))?;

            let mut len_buf = [0u8; 4];
            if reader.read_exact(&mut len_buf).is_err() {
                break;
            }

            let key_len = u32::from_le_bytes(len_buf) as u64;

            reader.read_exact(&mut len_buf)?;
            let val_len = u32::from_le_bytes(len_buf);

            let mut key = vec![0u8; key_len as usize];
            reader.read_exact(&mut key)?;

            if val_len == u32::MAX {
                index.remove(&key);
                pos += 8 + key_len;
            } else {
                let val_len = val_len as u64;
                let record_len = 8 + key_len + val_len;
                index. insert(key, LogPointer{offset: pos, len: record_len});
                pos += record_len;
            }




        }

        Ok(Self {
            writer: BufWriter::new(writer_file),
            reader,
            index,
            write_pos: pos,
        })


    }

    // Loops up the offset in RAM and reads value from disk
    pub fn get(&mut self, key: &[u8]) -> io::Result<Option<Vec<u8>>> {
        let Some(&ptr) = self.index.get(key) else {
            return Ok(None);
        };

        self.reader_seek(SeekFrom::Start(ptr.offset))?;

        let mut len_buf [0u8; 4];
        self.reader.read_exact(&mut len_buf)?;
        let key_len = u32::from_le_bytes(len_buf) as i64;

        self.reader.read_exact(&mut len_buf)?;
        let val_len = u32::from_le_bytes(len_buf) as usize;

        //Skip over bytes
        self.reader.seek(SeekFrom::current(key_len))?;

        lewt mut value = vec![0u8; val_len];
        self.reader.read_exact(&mut value)?;

        Ok(Some(value))


    }
    /// Appends a key-value pair to disk and updates index
    pub fn set(&mut self, key: &[u8], value: &[u8]) -> io::Result<()> {
        let key_len = key.len() as u32;
        let val_len = value.len() as u32; 


        self.writer.write_all(&key_len.to_le_bytes())?;
        self.writer.write_all(&val_len.to_le_bytes())?;
        self.writer.write_all(key)?;
        self.writer.write_all(value)?;
        self.writer.flush()?;


        let record_len = 8 + key.len() as u64 + value.len() as u64;

        self.index.insert(
            key.to_vec(),
            LogPointer {
                offset: self.write_pos,
                len: record_len,
            },

        );

        self.write_pos += record_len;
        Ok(())

    }

}


fn main() {
    println!("");
}
