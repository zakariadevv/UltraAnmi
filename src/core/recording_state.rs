use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordingState {
    Idle,
    Preparing,
    Recording,
    Paused,
    Finalizing,
    Failed,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum StateTransitionError {
    #[error("cannot start from {0:?}")]
    CannotStart(RecordingState),
    #[error("cannot pause from {0:?}")]
    CannotPause(RecordingState),
    #[error("cannot resume from {0:?}")]
    CannotResume(RecordingState),
    #[error("cannot stop from {0:?}")]
    CannotStop(RecordingState),
    #[error("cannot finalize from {0:?}")]
    CannotFinalize(RecordingState),
}

impl RecordingState {
    pub fn begin(self) -> Result<Self, StateTransitionError> {
        if self == Self::Idle {
            Ok(Self::Preparing)
        } else {
            Err(StateTransitionError::CannotStart(self))
        }
    }

    pub fn capture_ready(self) -> Result<Self, StateTransitionError> {
        if self == Self::Preparing {
            Ok(Self::Recording)
        } else {
            Err(StateTransitionError::CannotResume(self))
        }
    }

    pub fn pause(self) -> Result<Self, StateTransitionError> {
        if self == Self::Recording {
            Ok(Self::Paused)
        } else {
            Err(StateTransitionError::CannotPause(self))
        }
    }

    pub fn resume(self) -> Result<Self, StateTransitionError> {
        if self == Self::Paused {
            Ok(Self::Recording)
        } else {
            Err(StateTransitionError::CannotResume(self))
        }
    }

    pub fn stop(self) -> Result<Self, StateTransitionError> {
        match self {
            Self::Preparing | Self::Recording | Self::Paused => Ok(Self::Finalizing),
            other => Err(StateTransitionError::CannotStop(other)),
        }
    }

    pub fn finalized(self) -> Result<Self, StateTransitionError> {
        if self == Self::Finalizing {
            Ok(Self::Idle)
        } else {
            Err(StateTransitionError::CannotFinalize(self))
        }
    }

    pub fn fail(self) -> Self {
        Self::Failed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_start_pause_resume_stop_finalize_lifecycle() {
        let state = RecordingState::Idle.begin().unwrap();
        let state = state.capture_ready().unwrap();
        let state = state.pause().unwrap();
        let state = state.resume().unwrap();
        let state = state.stop().unwrap();
        let state = state.finalized().unwrap();

        assert_eq!(state, RecordingState::Idle);
    }

    #[test]
    fn rejects_invalid_transitions() {
        assert_eq!(
            RecordingState::Idle.pause(),
            Err(StateTransitionError::CannotPause(RecordingState::Idle))
        );
        assert_eq!(
            RecordingState::Recording.begin(),
            Err(StateTransitionError::CannotStart(RecordingState::Recording))
        );
    }

    #[test]
    fn can_stop_while_paused() {
        assert_eq!(
            RecordingState::Paused.stop(),
            Ok(RecordingState::Finalizing)
        );
    }
}
