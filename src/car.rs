use bitflags::bitflags;

bitflags! {
    #[derive(Clone, Copy, Default, Eq, PartialEq)]
    pub struct Lights : u32
    {
        const HEAD1 = crate::ffi::RM_LIGHT_HEAD1;
        const HEAD2 = crate::ffi::RM_LIGHT_HEAD2;
    }
}

bitflags! {
    #[derive(Clone, Copy, Default, Eq, PartialEq)]
    pub struct RaceCommand : u32
    {
        const PIT_ASKED = crate::ffi::RM_CMD_PIT_ASKED;
    }
}

#[derive(Copy, Clone)]
pub struct MsgColor {
    red: f32,
    green: f32,
    blue: f32,
    alpha: f32,
}

#[derive(Clone, Default)]
pub struct CarControl {
    pub steer: f32,
    pub accel_cmd: f32,
    pub brake_cmd: f32,
    pub clutch_cmd: f32,
    pub gear: i8,
    pub race_cmd: RaceCommand,
    pub msg: smallvec::SmallVec<[String; 4]>,
    pub color: MsgColor,
    pub light_cmd: Lights,
    pub brake_repetition_cmd: u32,
}

impl Default for MsgColor {
    fn default() -> Self {
        Self {
            red: 1.0f32,
            green: 1.0f32,
            blue: 1.0f32,
            alpha: 1.0f32,
        }
    }
}

impl Into<[f32; 4]> for MsgColor {
    fn into(self) -> [f32; 4] {
        [self.red, self.green, self.blue, self.alpha]
    }
}

fn msg_to_array<'this>(s: impl Iterator<Item = &'this str>) -> [[i8; 32]; 4] {
    let mut res: [[i8; 32]; 4] = Default::default();
    s.enumerate().for_each(|(index, msg)| {
        if let Some((end_index, _)) = msg
            .char_indices()
            .filter(|(ci, _)| *ci <= crate::ffi::RM_MSG_LEN as usize)
            .last()
        {
            res[index].copy_from_slice(bytemuck::cast_slice::<u8, i8>(msg[..end_index].as_bytes()));
        }
    });
    res
}

impl Into<crate::ffi::tCarCtrl> for CarControl {
    fn into(self) -> crate::ffi::tCarCtrl {
        crate::ffi::tCarCtrl {
            steer: self.steer,
            accelCmd: self.accel_cmd,
            brakeCmd: self.brake_cmd,
            clutchCmd: self.clutch_cmd,
            gear: self.gear as i32,
            raceCmd: self.race_cmd.bits() as i32,
            msg: msg_to_array(self.msg.iter().map(|st| st.as_str())),
            msgColor: self.color.into(),
            lightCmd: self.light_cmd.bits() as i32,
            brakeRepartitionCmd: self.brake_repetition_cmd as i32,
        }
    }
}
