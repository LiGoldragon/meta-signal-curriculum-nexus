//! One bounded rkyv request and reply over a placed Unix socket.
//! Client transport errors never imply that a Configure left the value unchanged.
use crate::{Input, Output};
use std::{io, path::Path};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::UnixStream,
    time::{Instant, timeout_at},
};

/// The contract contains only tags and one signed count of milliseconds.
const FRAME_LIMIT: u32 = 256;

async fn read_frame(stream: &mut UnixStream) -> io::Result<Vec<u8>> {
    let length = stream.read_u32().await?;
    if !(1..=FRAME_LIMIT).contains(&length) {
        return Err(invalid());
    }
    let mut bytes = vec![0; length as usize];
    stream.read_exact(&mut bytes).await?;
    Ok(bytes)
}

async fn write_frame(stream: &mut UnixStream, bytes: &[u8]) -> io::Result<()> {
    let length = u32::try_from(bytes.len()).map_err(|_| invalid())?;
    if !(1..=FRAME_LIMIT).contains(&length) {
        return Err(invalid());
    }
    stream.write_u32(length).await?;
    stream.write_all(bytes).await
}

/// A well-framed but invalid archive has no operation to dispatch.
pub async fn read_input(stream: &mut UnixStream) -> io::Result<Option<Input>> {
    let bytes = read_frame(stream).await?;
    Ok(rkyv::from_bytes::<Input, rkyv::rancor::Error>(&bytes).ok())
}

pub async fn write_output(stream: &mut UnixStream, output: &Output) -> io::Result<()> {
    let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(output).map_err(|_| invalid())?;
    write_frame(stream, &bytes).await
}

#[derive(Debug)]
pub enum ExchangeError {
    NotSent(io::Error),
    OutcomeUnknown(io::Error),
}

impl std::fmt::Display for ExchangeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotSent(error) => write!(formatter, "Meta request not sent: {error}"),
            Self::OutcomeUnknown(error) => write!(formatter, "Meta outcome unknown: {error}"),
        }
    }
}

impl std::error::Error for ExchangeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::NotSent(error) | Self::OutcomeUnknown(error) => Some(error),
        }
    }
}

/// The caller supplies the trusted operator path and independent absolute
/// control deadline. There is no retry; after an unknown Set, use a new Read.
pub async fn exchange(
    operator_path: &Path,
    deadline: Instant,
    input: Input,
) -> Result<Output, ExchangeError> {
    let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&input)
        .map_err(|_| ExchangeError::NotSent(invalid()))?;
    if Instant::now() >= deadline {
        return Err(ExchangeError::NotSent(expired()));
    }
    let mut stream = timeout_at(deadline, UnixStream::connect(operator_path))
        .await
        .map_err(|_| ExchangeError::NotSent(expired()))?
        .map_err(ExchangeError::NotSent)?;
    if Instant::now() >= deadline {
        return Err(ExchangeError::NotSent(expired()));
    }

    timeout_at(deadline, async {
        write_frame(&mut stream, &bytes).await?;
        let frame = read_frame(&mut stream).await?;
        let reply =
            rkyv::from_bytes::<Output, rkyv::rancor::Error>(&frame).map_err(|_| invalid())?;
        let valid = match (&input, &reply) {
            (Input::Configure(sent), Output::Configured(committed)) => sent == committed,
            (Input::Configure(_), Output::ConfigureRefused(_))
            | (Input::MatchedExchangeBudget, Output::Unavailable) => true,
            (Input::MatchedExchangeBudget, Output::MatchedExchangeBudgetObserved(value)) => {
                value.0 > 0
            }
            _ => false,
        };
        if !valid {
            return Err(invalid());
        }
        if Instant::now() >= deadline {
            return Err(expired());
        }
        Ok(reply)
    })
    .await
    .map_err(|_| ExchangeError::OutcomeUnknown(expired()))?
    .map_err(ExchangeError::OutcomeUnknown)
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid Curriculum Meta frame")
}

fn expired() -> io::Error {
    io::Error::new(io::ErrorKind::TimedOut, "Curriculum Meta deadline exceeded")
}
