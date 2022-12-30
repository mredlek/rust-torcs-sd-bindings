use std::path::PathBuf;

struct Distance(f64);

trait SectionDef {
    fn entries(&self) -> [SectionEntry];
}

enum SectionEntry {
    Section(&'static str, &'static dyn SectionDef),
    UnorderedMapping(&'static dyn SectionDef),
    OrderedMapping(&'static dyn SectionDef),
    ListFromZero(&'static dyn SectionDef),
    ListFromOne(&'static dyn SectionDef),
    PathBuf,
    String,
    Scale,
    Distance,
    Weight,
    Speed,
    NaturalNumber,
    WholeNumber,
    RationalNumber,
}

struct CarXmlPath;

struct CarXml {
    //#[section("driver")]
    driver: CarXmlDriver,
    //#[section("sound")]
    sound: CarXmlSound,
}

struct CarXmlDriver {
    xpos: Distance,
    ypos: Distance,
    zpos: Distance,
}

struct CarXmlSound {
    engine_sample: PathBuf,
    rpm_scale: f64,
}

/*

/* Sections in XML description files */

#define SECT_SIMU_SETTINGS			"Simulation Options"
#define SECT_CAR					"Car"
#define SECT_FRNT					"Front"
#define SECT_FRNTWING				"Front Wing"
#define SECT_FRNTWINGSHORT          "Front Wing Short"
#define SECT_FRNTWINGLONG           "Front Wing Long"
#define SECT_FRNTWINGROAD           "Front Wing Road"
#define SECT_FRNTAXLE				"Front Axle"
#define SECT_FRNTARB				"Front Anti-Roll Bar"
#define SECT_FRNTHEAVE				"Front Heave Spring"
#define SECT_FRNTRGTWHEEL			"Front Right Wheel"
#define SECT_FRNTLFTWHEEL			"Front Left Wheel"
#define SECT_FRNTRGTSUSP			"Front Right Suspension"
#define SECT_FRNTLFTSUSP			"Front Left Suspension"
#define SECT_FRNTRGTBRAKE			"Front Right Brake"
#define SECT_FRNTLFTBRAKE			"Front Left Brake"
#define SECT_FRNTDIFFERENTIAL		"Front Differential"
#define SECT_REAR					"Rear"
#define SECT_REARWING				"Rear Wing"
#define SECT_REARWINGSHORT          "Rear Wing Short"
#define SECT_REARWINGLONG           "Rear Wing Long"
#define SECT_REARWINGROAD           "Rear Wing Road"
#define SECT_REARAXLE				"Rear Axle"
#define SECT_REARARB				"Rear Anti-Roll Bar"
#define SECT_REARHEAVE				"Rear Heave Spring"
#define SECT_REARRGTWHEEL			"Rear Right Wheel"
#define SECT_REARLFTWHEEL			"Rear Left Wheel"
#define SECT_REARRGTSUSP			"Rear Right Suspension"
#define SECT_REARLFTSUSP			"Rear Left Suspension"
#define SECT_REARRGTBRAKE			"Rear Right Brake"
#define SECT_REARLFTBRAKE			"Rear Left Brake"
#define SECT_REARDIFFERENTIAL		"Rear Differential"
#define SECT_CENTRALDIFFERENTIAL	"Central Differential"
#define SECT_STEER                  "Steer"
#define SECT_BRKSYST                "Brake System"
#define SECT_AERODYNAMICS           "Aerodynamics"
#define SECT_ENGINE                 "Engine"
#define SECT_CLUTCH                 "Clutch"
#define SECT_DRIVETRAIN             "Drivetrain"
#define SECT_GEARBOX                "Gearbox"
#define SECT_DRIVER                 "Driver"
#define SECT_BONNET                 "Bonnet"
#define SECT_GROBJECTS              "Graphic Objects"
#define SECT_EXHAUST                "Exhaust"
#define SECT_LIGHT                  "Light"
#define SECT_FEATURES               "Features"

/* Parameter names */
#define PRM_CATEGORY		"category"
#define PRM_LEN				"body length"
#define PRM_WIDTH			"body width"
#define PRM_OVERALLLEN		"overall length"
#define PRM_OVERALLWIDTH	"overall width"
#define PRM_HEIGHT			"body height"
#define PRM_MASS			"mass"
#define PRM_FRWEIGHTREP		"front-rear weight repartition"
#define PRM_FRLWEIGHTREP	"front right-left weight repartition"
#define PRM_RRLWEIGHTREP	"rear right-left weight repartition"
#define PRM_GCHEIGHT		"GC height"
#define PRM_TANK			"fuel tank"
#define PRM_FUEL			"initial fuel"
#define PRM_CENTR			"mass repartition coefficient"
#define PRM_ROLLROTINERTIA		"roll rotational inertia"
#define PRM_PITCHROTINERTIA		"pitch rotational inertia"
#define PRM_YAWROTINERTIA		"yaw rotational inertia"
#define PRM_INERTIA			"inertia"
#define PRM_EFFICIENCY		"efficiency"
#define PRM_TYPE			"type"
#define PRM_SIZE			"size"

/* Tires */
#define PRM_MU				"mu"
#define PRM_RIMDIAM			"rim diameter"
#define PRM_TIREWIDTH			"tire width"
#define PRM_TIREHEIGHT			"tire height"
#define PRM_TIRERATIO			"tire height-width ratio"
#define PRM_RIDEHEIGHT			"ride height"
#define PRM_ROLLINGRESIST		"rolling resistance"
#define PRM_TOE				"toe"
#define PRM_CAMBER			"camber"
#define PRM_CA				"stiffness"
#define PRM_RFACTOR			"dynamic friction"
#define PRM_EFACTOR			"elasticity factor"
#define PRM_PRESSURE			"pressure"
#define PRM_LOADFMAX			"load factor max"
#define PRM_LOADFMIN			"load factor min"
#define PRM_OPLOAD			"operating load"
#define PRM_ALIGNTQFACTOR		"aligning torque factor"
#define PRM_OPTTEMP			"optimal temperature"
#define PRM_INITTEMP			"initial temperature"
#define PRM_COLDMUFACTOR		"cold mu factor"
#define PRM_HEATINGMULT			"heating multiplier"
#define PRM_AIRCOOLINGMULT		"air cooling multiplier"
#define PRM_SPEEDCOOLINGMULT	        "speed cooling multiplier"
#define PRM_WEARRATE			"wear rate multiplier"
#define PRM_FALLOFFTREADDEPTH	        "falloff tread depth"
#define PRM_FALLOFFGRIPMULT		"falloff grip multiplier"
#define PRM_REMAININGGRIPMULT	        "remaining grip multiplier"
#define PRM_IDEALTEMP	                "ideal temperature"
#define PRM_WEAR		        "wear"

#define PRM_SPR				"spring"
#define PRM_SUSPCOURSE		"suspension course"
#define PRM_BELLCRANK		"bellcrank"
#define PRM_PACKERS			"packers"
#define PRM_SLOWBUMP		"slow bump"
#define PRM_SLOWREBOUND		"slow rebound"
#define PRM_FASTBUMP		"fast bump"
#define PRM_FASTREBOUND		"fast rebound"
#define PRM_BUMPLVEL		"bump limit velocity"
#define PRM_REBOUNDLVEL		"rebound limit velocity"

#define PRM_XPOS			"xpos"
#define PRM_YPOS			"ypos"
#define PRM_ZPOS			"zpos"

#define PRM_STEERLOCK		"steer lock"
#define PRM_STEERSPD		"max steer speed"

#define PRM_BRKDIAM			"disk diameter"
#define PRM_BRKAREA			"piston area"
#define PRM_BRKREP			"front-rear brake repartition"
#define PRM_BRKPRESS		"max pressure"
#define PRM_EBRKPRESS		"emergency brake pressure"
#define PRM_BRKCOR_LR		"brake corr lr"
#define PRM_BRKCOR_FR		"brake corr fr"

#define PRM_CX				"Cx"
#define PRM_CL				"Clift"
#define PRM_CLBIAS			"Clift bias"
#define PRM_FCL				"front Clift"
#define PRM_RCL				"rear Clift"
#define PRM_FRNTAREA		"front area"
#define PRM_WINGAREA		"area"
#define PRM_WINGANGLE		"angle"
#define PRM_WINGANGLEVARIABLE "variable"

#define PRM_WINGTYPE		"wing type"
#define PRM_AOAATMAX		"aoa at max"
#define PRM_AOAATZERO		"aoa at zero"
#define PRM_AOAOFFSET		"aoa offset"

#define PRM_CLMAX			"clift max"
#define PRM_CLATZERO		"clift at zero"
#define PRM_CLASYMP			"clift asymptotic"
#define PRM_DELAYDECREASE	"clift delay"
#define PRM_CURVEDECREASE	"clift curve"

#define PRM_ANGLEOFSTALL	"angle of stall"
#define PRM_STALLWIDTH		"stall width"
#define PRM_ASPECTRATIO		"aspect ratio"

/* Engine */
#define PRM_REVSLIM			"revs limiter"
#define PRM_REVSMAX			"revs maxi"
#define PRM_TICKOVER		"tickover"
#define PRM_RPM				"rpm"
#define PRM_TQ				"Tq"
#define ARR_DATAPTS			"data points"
#define PRM_FUELCONS		"fuel cons factor"
#define PRM_ENGBRKCOEFF		"brake coefficient"
#define PRM_ENGBRKLINCOEFF	"brake linear coefficient"
#define PRM_POWER			"power"
#define PRM_TURBO			"turbo"
#define PRM_TURBO_RPM		"turbo rpm"
#define PRM_TURBO_FACTOR	"turbo factor"
#define PRM_TURBO_LAG		"turbo lag"
#define PRM_CAPACITY		"capacity"
#define PRM_CYLINDERS		"cylinders"
#define PRM_ENGSHAPE		"shape"
#define PRM_ENGPOS			"position"

#define PRM_RATIO			"ratio"
#define PRM_BIAS			"bias"

#define ARR_GEARS			"gears"
#define PRM_SHIFTTIME		"shift time"

#define	PRM_ROLLCENTER		"roll center height"

#define LST_RANGES			"Ranges"
#define PRM_THRESHOLD		"threshold"
#define PRM_CAR				"car"
#define PRM_WHEELSON		"wheels"
#define PRM_TEMPLATE		"template"
#define PRM_ENV				"env"
#define PRM_BONNET			"bonnet"
#define PRM_WHEEL_TEXTURE	"wheel texture"
#define PRM_SHADOW_TEXTURE	"shadow texture"

#define SECT_STEERWHEEL	    "Steer Wheel"
#define PRM_SW_MODEL        "model"
#define PRM_SW_MODELHR      "hi res model"
#define PRM_SW_ANGLE        "angle"
#define PRM_SW_MOVT         "movt"

#define LST_DRIVER          "Driver"
#define PRM_DRIVERSTEER     "steer"
#define PRM_DRIVERMODEL     "driver"

#define LST_REARWING        "RearWing"
#define PRM_REARWINGANGLE   "angle"
#define PRM_REARWINGMODEL   "rearwing"

#define SECT_COCKPIT		"cockpit"
#define PRM_MODELCOCKPIT	"model cockpit"

#define SECT_WING_MODEL		"wing model"
#define PRM_WING_1			"model short oval"
#define PRM_WING_2			"model long oval"
#define PRM_WING_3          "model road"

#define PRM_MIN_TQ_BIAS		"min torque bias"
#define PRM_MAX_TQ_BIAS		"max torque bias"
#define PRM_MAX_SLIP_BIAS	"max slip bias"
#define PRM_COAST_MAX_SLIP_BIAS "coast max slip bias"
#define PRM_LOCKING_TQ		"locking input torque"
#define PRM_VISCOSITY_FACTOR	"viscosity factor"


#define VAL_DIFF_NONE           "NONE"
#define VAL_DIFF_SPOOL          "SPOOL"
#define VAL_DIFF_FREE           "FREE"
#define VAL_DIFF_LIMITED_SLIP	"LIMITED SLIP"
#define VAL_DIFF_LOCKING     	"LOCKING"
#define VAL_DIFF_VISCOUS_COUPLER "VISCOUS COUPLER"
#define VAL_DIFF_15WAY_LSD	"1.5 WAY LSD"
#define VAL_DIFF_ELECTRONIC_LSD	"ELECTRONIC LSD"

#define VAL_TRANS_RWD		"RWD"
#define VAL_TRANS_FWD		"FWD"
#define VAL_TRANS_4WD		"4WD"

#define VAL_ENGSHAPE_V		"v"
#define VAL_ENGSHAPE_L		"l"
#define VAL_ENGSHAPE_H		"h"
#define VAL_ENGSHAPE_W		"w"

#define VAL_ENGPOS_FRONT		"front"
#define VAL_ENGPOS_FRONTMID		"front-mid"
#define VAL_ENGPOS_MID          "mid"
#define VAL_ENGPOS_REARMID		"rear-mid"
#define VAL_ENGPOS_REAR         "rear"

/* graphic */
#define PRM_TACHO_TEX           "tachometer texture"
#define PRM_TACHO_XSZ           "tachometer width"
#define PRM_TACHO_YSZ           "tachometer height"
#define PRM_TACHO_XPOS          "tachometer x pos"
#define PRM_TACHO_YPOS          "tachometer y pos"
#define PRM_TACHO_NDLXSZ        "tachometer needle width"
#define PRM_TACHO_NDLYSZ        "tachometer needle height"
#define PRM_TACHO_XCENTER       "tachometer needle x center"
#define PRM_TACHO_YCENTER       "tachometer needle y center"
#define PRM_TACHO_XDIGITCENTER	"tachometer digit x center"
#define PRM_TACHO_YDIGITCENTER	"tachometer digit y center"
#define PRM_TACHO_MINVAL        "tachometer min value"
#define PRM_TACHO_MAXVAL        "tachometer max value"
#define PRM_TACHO_MINANG        "tachometer min angle"
#define PRM_TACHO_MAXANG        "tachometer max angle"

#define PRM_SPEEDO_TEX          "speedometer texture"
#define PRM_SPEEDO_XSZ          "speedometer width"
#define PRM_SPEEDO_YSZ          "speedometer height"
#define PRM_SPEEDO_XPOS         "speedometer x pos"
#define PRM_SPEEDO_YPOS         "speedometer y pos"
#define PRM_SPEEDO_NDLXSZ       "speedometer needle width"
#define PRM_SPEEDO_NDLYSZ       "speedometer needle height"
#define PRM_SPEEDO_XCENTER      "speedometer needle x center"
#define PRM_SPEEDO_YCENTER      "speedometer needle y center"
#define PRM_SPEEDO_XDIGITCENTER	"speedometer digit x center"
#define PRM_SPEEDO_YDIGITCENTER	"speedometer digit y center"
#define PRM_SPEEDO_MINVAL       "speedometer min value"
#define PRM_SPEEDO_MAXVAL       "speedometer max value"
#define PRM_SPEEDO_MINANG       "speedometer min angle"
#define PRM_SPEEDO_MAXANG       "speedometer max angle"
#define PRM_SPEEDO_DIGITAL      "speedometer digital"

#define PRM_NEEDLE_RED			"needle red"
#define PRM_NEEDLE_GREEN		"needle green"
#define PRM_NEEDLE_BLUE			"needle blue"
#define PRM_NEEDLE_ALPHA		"needle alpha"

#define PRM_WHEEL_3D            "3d wheel"
#define PRM_FRONT_WHEEL_3D      "3d front wheel"
#define PRM_REAR_WHEEL_3D       "3d rear wheel"

/* Lights */
#define	VAL_LIGHT_HEAD1		"head1"
#define	VAL_LIGHT_HEAD2		"head2"
#define	VAL_LIGHT_BRAKE		"brake"
#define	VAL_LIGHT_BRAKE2	"brake2"
#define	VAL_LIGHT_REVERSE	"reverse"
#define	VAL_LIGHT_REAR		"rear"

/* Simulation Options */
#define PRM_DAMAGE_TYRES            "damage/tyres"
#define PRM_DAMAGE_SUSPENSION       "damage/suspension"
#define PRM_DAMAGE_ALIGNMENT        "damage/alignment"
#define PRM_DAMAGE_AERO             "damage/aero"
#define PRM_MODEL_AEROFLOW          "model/aero/flow"
#define PRM_MODEL_AERO_FACTOR       "model/aero/factor"
#define PRM_MODEL_TYRE_TEMPERATURE  "model/tyre/temperature"

// Collision constants.
#define SEM_COLLISION			0x01
#define SEM_COLLISION_XYSCENE	        0x02
#define SEM_COLLISION_CAR		0x04
#define SEM_COLLISION_Z			0x08
#define SEM_COLLISION_Z_CRASH	        0x10

/* features */
#define PRM_AEROTOCG            "shifting aero coordinates"
#define PRM_SLOWGRIP            "fixed low speed grip"
#define PRM_REALGEARCHANGE      "realistic gear change"
#define PRM_REVLIMIT            "realistic rev limiter"
#define PRM_TIRETEMPDEG         "tire temperature and degradation"
#define PRM_FIXEDWHEELFORCE     "fixed wheel force"
#define PRM_TCLINSIMU           "enable tcl"
#define PRM_ABSINSIMU           "enable abs"
#define PRM_ESPINSIMU           "enable esp"
#define PRM_LIMITEDGROUNDEFFECT	"enable cliftlimit"
#define VAL_YES                 "yes"
#define VAL_NO                  "no"
#define FEAT_AEROTOCG               0x01        //shift aero coordinates with the CG
#define FEAT_SLOWGRIP               0x02        //fix magic formula divergence at low speeds
#define FEAT_REALGEARCHANGE         0x04        //neutral between old and new gears without autoclutch
#define FEAT_REVLIMIT               0x08        //rev drop when hitting the limit
#define FEAT_TIRETEMPDEG            0x10        //tire temperature and degradation
#define FEAT_FIXEDWHEELFORCE        0x20        //fixed wheel force in SimWheelUpdateForce
#define FEAT_TCLINSIMU              0x40        //TCL simulation with 500 Hz at single wheels and engine
#define FEAT_ABSINSIMU              0x80        //ABS simulation with 500 Hz at single wheels
#define FEAT_ESPINSIMU              0x100       //ESP simulation with 500 Hz at single wheels
#define FEAT_LIMITEDGROUNDEFFECT    0x200       //Limit for Clift is enabled

*/
