use std::ops::Mul;

use uom::ConstZero;

use crate::{
    c_api::track::{SegmentAngle, TrackRelativeSide, TrackSeg, TrkLocPos},
    prelude::*,
};

pub struct RobotTools;

pub trait RobotToolsTrackSegExt {
    fn rt_width(&self, to_start: Length) -> Length;
}

impl RobotTools {
    pub fn track_get_width<'track>(this: &impl TrackSeg<'track>, to_start: Length) -> Length {
        this.start_width() + to_start * this.kyl().value
    }

    pub fn track_local_to_global<'track>(
        pos: &impl TrkLocPos<'track>,
        flag: TrackRelativeSide,
    ) -> LengthPoint2 {
        /*
        let to_right = match flag {
            TrackRelativeSide::ToLeft => {
                let width =
                    Self::track_get_width(&pos.seg(), Length::new::<meter>(pos.to_start().value));
                width - pos.to_left()
            }
            TrackRelativeSide::ToRight => pos.to_right(),
            TrackRelativeSide::ToMiddle => {
                let width = Self::track_get_width(&pos.seg(), pos.to_start());
                width / 2.0 + pos.to_middle()
            }
        };

        let start_to_end = Rotation2::new(pos.seg().angle(SegmentAngle::ZStart).value);
        let start_to_right = start_to_end / QUARTER_TURN_ROTATION;

        match pos.seg().seg_type() {
            crate::c_api::track::TrackSegType::Right(seg) => todo!(),
            crate::c_api::track::TrackSegType::Left(seg) => todo!(),
            crate::c_api::track::TrackSegType::Straight(seg) => {
                let tr: Length = match pos.seg().seg_type2() {
                    crate::c_api::track::TrackSegType2::Main
                    | crate::c_api::track::TrackSegType2::LeftSide
                    | crate::c_api::track::TrackSegType2::RightSide => to_right,
                    crate::c_api::track::TrackSegType2::LeftBorder
                    | crate::c_api::track::TrackSegType2::RightBorder => {
                        to_right - pos.seg().kyl().value * pos.to_start()
                    }
                };
                let foo: nalgebra::Vector2<Length> = Vector2::new(pos.to_start(), Length::ZERO);
                pos.seg()
                    .vertex(crate::c_api::track::SegmentCorner::StartRight)
                    .xy()
                    + Vector2::new(pos.to_start(), Length::ZERO) * start_to_end
            }
        }*/

        todo!()
    }
}
