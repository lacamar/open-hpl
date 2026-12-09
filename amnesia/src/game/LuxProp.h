/*
 * Copyright © 2009-2020 Frictional Games
 * 
 * This file is part of Amnesia: The Dark Descent.
 * 
 * Amnesia: The Dark Descent is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version. 

 * Amnesia: The Dark Descent is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 * 
 * You should have received a copy of the GNU General Public License
 * along with Amnesia: The Dark Descent.  If not, see <https://www.gnu.org/licenses/>.
 */

#ifndef LUX_PROP_H
#define LUX_PROP_H

//----------------------------------------------

#include "LuxEntity.h"
#include "LuxSavedEngineTypes.h"
#include "RustLuxProp.h"
#include "RustLuxPropA5.h"
#include <map>
#include <type_traits>


//----------------------------------------------

class iLuxInteractConnection;
class iLuxInteractConnection_SaveData;

//----------------------------------------------

class cLuxInteractData_Grab
{
public:
	bool mbGrabUseDepth;
	float mfGrabDepth;
	float mfGrabDepthInc;
	float mfGrabMinDepth;
	float mfGrabMaxDepth;
	bool mbGrabUseOffset;
	cVector3f mvGrabPositionOffset;
	cVector3f mvGrabRotationOffset;
	float mfGrabThrowImpulse;
	float mfGrabMassMul;
	float mfForceMul;
	float mfTorqueMul;
	bool mbUseRotation;
};

class cLuxInteractData_Push
{
public:
	bool mbPushAtPoint;
	float mfPushForceMul;
	float mfPushImpulse;
};

class cLuxInteractData_Slide
{
public:
	float mfSlideMaxSpeed;
	float mfSlideSlowDownFactor;
	float mfSlideSpeedFactor;
	float mfSlideThrowImpulse;
};

class iLuxInteractData_RotateBase
{
public:
	float mfMoveMaxSpeed;
	float mfMoveSlowDownFactor;
	float mfMoveSpeedFactor;
	float mfMoveThrowImpulse;
};

class cLuxInteractData_SwingDoor : public iLuxInteractData_RotateBase
{
public:
	
};

class cLuxInteractData_Lever : public iLuxInteractData_RotateBase
{
public:
};

class cLuxInteractData_Wheel : public iLuxInteractData_RotateBase
{
public:
	
};

//----------------------------------------------
class iLuxProp;
struct OhplA5Dump;

//----------------------------------------------

class OhplGa4VarsAdapter
{
public:
	OhplGa4VarsAdapter(cResourceVarsObject *apVars) : mpVars(apVars) { mVars.ops = &gOps; mVars.ctx = this; }
	OhplGa4VarsAdapter &Slot(int alSlot, tString &asDest) { mmapSlots[alSlot] = &asDest; return *this; }
	OhplGa4VarsAdapter &Slots(int alSlot, tStringVec &avDest) { mmapVecSlots[alSlot] = &avDest; return *this; }
	const OhplGa4Vars *Vars() const { return &mVars; }

private:
	static tString Name(const unsigned char *n, size_t len) { return tString((const char *)n, len); }
	static OhplGa4VarsAdapter *Me(void *c) { return (OhplGa4VarsAdapter *)c; }

	static void GetString(void *c, const unsigned char *n, size_t len, const unsigned char *d, size_t dlen, void (*out)(void *, const unsigned char *, size_t), void *oc)
	{
		tString s = Me(c)->mpVars->GetVarString(Name(n, len), tString((const char *)d, dlen));
		out(oc, (const unsigned char *)s.data(), s.size());
	}
	static bool GetBool(void *c, const unsigned char *n, size_t len, bool d) { return Me(c)->mpVars->GetVarBool(Name(n, len), d); }
	static float GetFloat(void *c, const unsigned char *n, size_t len, float d) { return Me(c)->mpVars->GetVarFloat(Name(n, len), d); }
	static int GetInt(void *c, const unsigned char *n, size_t len, int d) { return Me(c)->mpVars->GetVarInt(Name(n, len), d); }
	static void GetVec3(void *c, const unsigned char *n, size_t len, const float *d, float *out)
	{
		cVector3f v = Me(c)->mpVars->GetVarVector3f(Name(n, len), cVector3f(d[0], d[1], d[2]));
		out[0] = v.x; out[1] = v.y; out[2] = v.z;
	}
	static void GetColor(void *c, const unsigned char *n, size_t len, const float *d, float *out)
	{
		cColor v = Me(c)->mpVars->GetVarColor(Name(n, len), cColor(d[0], d[1], d[2], d[3]));
		out[0] = v.r; out[1] = v.g; out[2] = v.b; out[3] = v.a;
	}
	static void Put(void *c, int alSlot, const unsigned char *s, size_t len)
	{
		OhplGa4VarsAdapter *me = Me(c);
		std::map<int, tString *>::iterator it = me->mmapSlots.find(alSlot);
		if (it != me->mmapSlots.end())
		{
			it->second->assign((const char *)s, len);
			return;
		}
		std::map<int, tStringVec *>::iterator vit = me->mmapVecSlots.find(alSlot);
		if (vit != me->mmapVecSlots.end())
			vit->second->push_back(tString((const char *)s, len));
	}

	static const OhplGa4VarsOps gOps;
	cResourceVarsObject *mpVars;
	OhplGa4Vars mVars;
	std::map<int, tString *> mmapSlots;
	std::map<int, tStringVec *> mmapVecSlots;
};

inline const OhplGa4VarsOps OhplGa4VarsAdapter::gOps = {
	&OhplGa4VarsAdapter::GetString, &OhplGa4VarsAdapter::GetBool, &OhplGa4VarsAdapter::GetFloat, &OhplGa4VarsAdapter::GetInt,
	&OhplGa4VarsAdapter::GetVec3, &OhplGa4VarsAdapter::GetColor, &OhplGa4VarsAdapter::Put};

//----------------------------------------------

class cLuxPropConnectedProp  : public iSerializable
{
	kSerializableClassInit(cLuxPropConnectedProp)
public:
	tString msName;
};

//----------------------------------------------

class iLuxProp_SaveData : public iLuxEntity_SaveData
{
	kSerializableClassInit(iLuxProp_SaveData)
public:
	virtual ~iLuxProp_SaveData();

	////////////////
	//Properties
	tString msFileName;
	cMatrixf m_mtxOnLoadTransform;
	cVector3f mvOnLoadScale;

	float mfHealth;

	bool mbCheckOutsidePlayer;

	bool mbEffectsActive;
	float mfEffectsAlpha;

	bool mbStaticPhysics;

	bool mbMoving;

	bool mbMovingLinear;
	float mfMoveLinearMaxSpeed;
	float mfMoveLinearAcc;
	float mfMoveLinearSpeed;
	float mfMoveLinearSlowdownDist;
	cVector3f mvMoveLinearGoal;

	bool mbMovingAngular;
	float mfMoveAngularMaxSpeed;
	float mfMoveAngularAcc;
	float mfMoveAngularSpeed;
	float mfMoveAngularSlowdownDist;
	cMatrixf m_mtxMoveAngularGoal;
	
	bool mbMoveAngularNoGoal;
	cVector3f mvMoveAngularNoGoalDir;
	
	bool mbMoveAngularUseOffset;
	cVector3f mvMoveAngularWorldOffset;
	cVector3f mvMoveAngularLocalOffset;

	int mlCurrentNonLoopAnimIndex;
	tString msAnimCallback;

    cMatrixf mpParentBoneOffsetMatrix;
    tString msParentEntityName;
	tString msParentBoneName;

    float mfBodyMassBackup;
    bool mbBodyCollideBackup;
    bool mbBodyCollideCharacterBackup;
    bool mbBodyActiveBackup;
    cMatrixf mBodyMatrixBackup;

	cContainerVec<cLuxProp_AttachedProp> mvAttachedProps;

	cContainerVec<cLuxPropConnectedProp> mvConnectedProps;

	////////////////
	//Data
	cEngineMeshEntity_SaveData mMeshEntity;

	cContainerVec<cEngineBody_SaveData> mvBodies;
	cContainerVec<cEngineJoint_SaveData> mvJoints;
	cContainerVec<cEnginePS_SaveData> mvPS;
	cContainerVec<cEngineBeam_SaveData> mvBeams;
	cContainerVec<cEngineLight_SaveData> mvLights;
	cContainerVec<cEngineSound_SaveData> mvSounds;
	cContainerVec<cEngineBillboard_SaveData> mvBillboards;

	cContainerVec<iLuxInteractConnection_SaveData*> mvInteractConnections;

	////////////////
	//Methods
	cEnginePS_SaveData* GetParticleSystem(cParticleSystem* apPS);
	cEngineSound_SaveData* GetSoundEntity(cSoundEntity* apSound);
	cEngineJoint_SaveData* GetJoint(iPhysicsJoint* apJoint);

	iLuxEntity* CreateEntity(cLuxMap *apMap);
};

//----------------------------------------------

class cLuxProp_LightData
{
public:
	cColor mOnColor;
	float mfOnRadius;
	bool mbFlickering;
};

class cLuxProp_BillboardData
{
public:
	cColor mOnColor;
	bool mbConnectedToLight;
};

class cLuxProp_PSData
{
public:
	iEntity3D *mpParent;
	tString msName;
	tString msDataName;
	cMatrixf m_mtxLocalTransform;
};

class cLuxProp_BodyData
{
public:
    float mfMass;
};

//----------------------------------------------

class LuxPropDefaultBodySettings
{
public:
	bool mbCollideCharacter;
};

//----------------------------------------------

class OhplA5eStr
{
public:
	OhplA5eStr(uint64_t ahState, int alSlot) : mhState(ahState), mlSlot(alSlot) {}
	operator tString() const { size_t n = 0; const char *p = ohpl_a5e_str_get(mhState, mlSlot, &n); return tString(p, n);}
	OhplA5eStr &operator=(const tString &asX){ ohpl_a5e_str_set(mhState, mlSlot, (const unsigned char*)asX.data(), asX.size()); return *this;}
	OhplA5eStr &operator=(const OhplA5eStr &aX){ return *this = (tString)aX;}
	const char *c_str() const { size_t n = 0; return ohpl_a5e_str_get(mhState, mlSlot, &n);}
	bool empty() const { size_t n = 0; ohpl_a5e_str_get(mhState, mlSlot, &n); return n==0;}
	bool operator==(const char *apX) const { return tString(*this)==apX;}
	bool operator!=(const char *apX) const { return tString(*this)!=apX;}

private:
	uint64_t mhState;
	int mlSlot;
};

inline tString operator+(const char *apX, const OhplA5eStr &aY){ return apX + (tString)aY;}
inline tString operator+(const tString &asX, const OhplA5eStr &aY){ return asX + (tString)aY;}
inline tString operator+(const OhplA5eStr &aX, const char *apY){ return (tString)aX + apY;}
inline tString operator+(const OhplA5eStr &aX, const tString &asY){ return (tString)aX + asY;}

static_assert(std::is_standard_layout<cMatrixf>::value && sizeof(cMatrixf)==64 && sizeof(cVector3f)==12 && sizeof(cColor)==16, "state mirror types");

//----------------------------------------------

class iLuxProp : public iLuxEntity
{
typedef iLuxEntity super_class;
friend class cLuxSavedGameEntity;
friend class iLuxPropLoader;
friend class cLuxProp_WorldCollisionCallback;
friend class OhplGa4Run;
friend struct OhplA5Dump;
public:
	iLuxProp(const tString &asName, int alID, cLuxMap *apMap, eLuxPropType aPropType);
	virtual ~iLuxProp();

	//////////////////////
	//Base state (Rust arena entry)
	OhplA5eState &S(){ return *mpState;}
	OhplGa4Base &Base(){ return mpState->base;}
	OhplA5eStr Str(eOhplA5eStr aSlot){ return OhplA5eStr(mhState, aSlot);}
	cMatrixf &OnLoadTransformRef(){ return *(cMatrixf*)mpState->on_load_transform;}
	cVector3f &OnLoadScaleRef(){ return *(cVector3f*)mpState->on_load_scale;}
	cMatrixf &ParentBoneOffsetMatrix(){ return *(cMatrixf*)mpState->parent_bone_offset;}
	cMatrixf &BodyMatrixBackup(){ return *(cMatrixf*)mpState->body_matrix_backup;}
	cColor &EffectsOffLightColor(){ return *(cColor*)mpState->effects_off_light_color;}

	//////////////////////
	//General
	void SetupAfterLoad(cWorld *apWorld);

	void OnUpdate(float afTimeStep);

	virtual float OnInteractDebugDraw(cGuiSet *apSet,iFontData *apFont, float afStartY){return afStartY;}

	void BeforeEntityDestruction();

	virtual void OnRenderSolid(cRendererCallbackFunctions* apFunctions);
    
	//////////////////////
	//Actions
	void GiveDamage(float afAmount, int alStrength);

	void SetDisableCollisionUntilOutSidePlayer(bool abX);

	void MoveLinearTo(const cVector3f& avGoal, float afAcc, float afMaxSpeed, float afSlowdownDist, bool abResetSpeed);
	void MoveAngularTo(	const cMatrixf& a_mtxGoal, float afAcc, float afMaxSpeed, float afSlowdownDist, bool abResetSpeed, bool abUseOffset,
						const cVector3f &avWorldOffset, const cVector3f &avLocalOffset);
	void RotateAtSpeed(	float afAcc, float afGoalSpeed, const cVector3f& avAxis, bool abResetSpeed,
						bool abUseOffset, const cVector3f &avWorldOffset, const cVector3f &avLocalOffset);
	void StopMove();
	
	void FadeInMeshEntity(float afTime);

	void ResetProperties();

	/**
	 * asCallback only used if loop is false! Callback syntax: MyFunc(string asProp)
	 */
	void PlayAnimation(const tString& asName, float afFadeTime, bool abLoop, const tString& asCallback);

	void StopAnimation();

	void PlayCurrentAnimation(float afFadeTime, bool abLoop);
	void PauseCurrentAnimation(float afFadeTime);
	void SetAnimationSpeed(float afSpeed);
	void SetAnimationPosition(float afPos);

	//////////////////////
	//Properties
	eLuxPropType GetPropType(){ return mPropType;}
	
	void SetHealth(float afX);
	float GetHealth(){ return S().health;}

	void SetEffectsActive(bool abActive, bool abFadeAndPlaySounds);

	float GetEffectsAlpha(){ return S().base.effects_alpha;}

	void SetIsInteractedWith(bool abX){  S().interacted_with = abX;}
	bool IsInteractedWith(){  return S().interacted_with;}

	bool IsMoving(){ return S().base.moving; }
	
	virtual cLuxInteractData_Grab* GetGrabData(){ return NULL;}
	virtual cLuxInteractData_Push* GetPushData(){ return NULL;}
	virtual cLuxInteractData_Slide* GetSlideData(){ return NULL;}
	virtual iLuxInteractData_RotateBase* GetMoveBaseData(){ return NULL;}

	virtual iEntity3D* GetAttachEntity();

	virtual bool ShowOutlinesOnConnectedBodies(){ return true;}
	
	const cMatrixf& GetOnLoadTransform(){ return OnLoadTransformRef(); }

	bool GetStaticPhysics(bool abX){ return S().static_physics;}
	void SetStaticPhysics(bool abX);

	//////////////////////
	//Attached Prop
	iLuxProp* GetAttachmentParent(){ return mpAttachmentParent;}
	void SetAttachmentParent(iLuxProp *apProp){mpAttachmentParent = apProp; }

	void AddAndAttachProp(const tString& asName, const tString& asFileName, const cMatrixf& a_mtxOffset);
	bool DestroyAttachedProp(const tString& asName);
	void DestroyAttachedProp(cLuxProp_AttachedProp *pProp);
	bool RemoveAttachedProp(iLuxProp *apProp);
	bool HasAttachedProp(){ return mlstAttachedProps.empty()==false; }
	

    //////////////////////
	//Connections
	int AddInteractConnection(iLuxInteractConnection *apConnection);
	iLuxInteractConnection* GetInteractionConnectionFromIndex(int alIndex);
	iLuxInteractConnection* GetInteractionConnectionFromName(const tString& asName);
	void DestroyInteractConnection(iLuxInteractConnection *apConnection);
	int GetInteractionConnectionNum(){ return (int)mvInteractConnections.size(); }

	void InteractConnectionLimit(int alState);
	void InteractConnectionTurn(float afAngle, float afPrevAngle, float afMinAngle, float afMaxAngle);

	//////////////////////
	//Data
	cMeshEntity * GetMeshEntity(){ return mpMeshEntity;}
	virtual cMeshEntity* GetEffectMeshEntity(){ return mpMeshEntity;}

	int GetBodyNum(){ return (int)mvBodies.size();}
	iPhysicsBody* GetBody(int alIdx){ return mvBodies[alIdx];}
	iPhysicsBody* GetBodyFromID(int alID);
	int GetBodyIndexFromName(const tString& asName);

	iPhysicsBody* GetMainBody(){ return mpMainBody ? mpMainBody : mvBodies[0];}
		
	//////////////////////
	//Save data stuff
	virtual void SaveToSaveData(iLuxEntity_SaveData* apSaveData);
	virtual void LoadFromSaveData(iLuxEntity_SaveData* apSaveData);
	virtual void SetupSaveData(iLuxEntity_SaveData *apSaveData);

	//////////////////////
	//Rust replay (see OhplGa4Run)
	virtual void Ga4ApplyOp(const OhplGa4Op &aOp);
	virtual bool Ga4InsanityInFov(){ return false;}
	void Ga4MovePush(const float *apAdd, float *apOut);
	bool Ga4OutsideCollides(int alIdx);

    void SetParentBone(cBoneState * apParentBone, const cMatrixf & apParentBoneOffsetMatrix, tString asParentName, tString asParentBoneName);
    void DetachFromParentBone();
protected:
    void UpdateParentBone(float afTimeStep);

	void OnSetActive(bool abX);

	virtual void OnHealthChange(){}
	virtual void OnDamage(float afAmount, int alStrength){}

	virtual void OnConnectionStateChange(iLuxEntity *apEntity, int alState){}
	virtual eLuxFocusCrosshair GetFocusCrosshair(iPhysicsBody *apBody, const cVector3f &avPos){ return CanInteract(apBody) ? eLuxFocusCrosshair_Grab : eLuxFocusCrosshair_Default;}
	virtual void OnResetProperties(){}

	virtual void OnSetupAfterLoad(cWorld *apWorld){}
	virtual void UpdatePropSpecific(float afTimeStep){}
	virtual void ImplementedOnSetActive(bool abX){}
	virtual void BeforePropDestruction(){}

	virtual void OnStartMove(){}

	void UpdateAttachedProps(float afTimeStep, bool abForceUpdate);
	OhplGa4EffectsIn Ga4EffectsEnv(bool abActive, bool abFade);
	const OhplGa4LightData *Ga4Lights(){ return mvEffectLightData.empty() ? NULL : (const OhplGa4LightData*)&mvEffectLightData[0]; }
	int Ga4LightNum(){ return (int)mvLights.size(); }

	void UpdateAnimation(float afTimeStep);

	void SetupEffectData();
	bool BillboardConnectedToLight(cBillboard *apBB);
	void UpdateEffectFading(float afTimeStep);
	
	void UpdateMoveSoundVolume();

	void UpdateMoving(float afTimeStep);
	
	void UpdateMeshFading(float afTimeStep);


	void UpdateCheckIfOutsidePlayer(float afTimeStep);

	cVector3f GetWorldCenterPos();

	//////////////
	//Variables
	cBoneState * mpParentBone;

	iLuxProp *mpAttachmentParent;
	tLuxProp_AttachedPropList mlstAttachedProps;

	tStringVec mvConnectedProps;

	//////////////
	//Data
	cWorld *mpWorld;
	std::vector<iPhysicsBody*> mvBodies;
	std::vector<iPhysicsJoint*> mvJoints;

	std::vector<cEntityBodyExtraData> mvBodyExtraData;

	std::vector<LuxPropDefaultBodySettings> mvDefaultBodySettings;

	std::vector<iLight*> mvLights;
	std::vector<cParticleSystem*> mvParticleSystems;
	std::vector<cBillboard*> mvBillboards;
	std::vector<cBeam*> mvBeams;
	std::vector<cSoundEntity*> mvSoundEntities;

	std::vector<iLuxInteractConnection*> mvInteractConnections;

	std::vector<cLuxProp_BodyData> mvBodyData;
	std::vector<cLuxProp_PSData> mvEffectPSData;
	std::vector<cLuxProp_BillboardData> mvEffectBillboardData;
	std::vector<cLuxProp_LightData> mvEffectLightData;

	cMeshEntity *mpMeshEntity;

	iPhysicsBody *mpMainBody;

	cSoundEntity* mpMoveLoopSound;

	uint64_t mhState;
	OhplA5eState *mpState;
	
private:
	eLuxPropType mPropType;
};

//----------------------------------------------

static_assert(sizeof(cLuxProp_LightData) == sizeof(OhplGa4LightData), "light data layout");

/**
 * Applies the ops of one Rust call in order, as they are issued. A re-entrant op (script, entity
 * creation) runs right there: Rust has handed over its state and re-reads it afterwards.
 */
class OhplGa4Run
{
public:
	OhplGa4Run(iLuxProp *apProp) : mpProp(apProp)
	{
		mSink.ctx = this; mSink.push = &Push;
		mHost.ctx = this; mHost.move_push = &MovePush; mHost.outside_collides = &OutsideCollides;
		mHost.insanity_in_fov = &InsanityInFov;	}
	const OhplGa4Sink *Sink() const { return &mSink; }
	const OhplGa4Host *Host() const { return &mHost; }
	void Finish() {}

private:
	static OhplGa4Run *Me(void *c){ return (OhplGa4Run*)c; }
	static void Push(void *c, const OhplGa4Op *op){ OhplGa4Op o = *op; Me(c)->mpProp->Ga4ApplyOp(o); }
	static void MovePush(void *c, const float *add, float *out){ Me(c)->mpProp->Ga4MovePush(add, out); }
	static bool OutsideCollides(void *c, int i){ return Me(c)->mpProp->Ga4OutsideCollides(i); }
	static bool InsanityInFov(void *c){ return Me(c)->mpProp->Ga4InsanityInFov(); }

	iLuxProp *mpProp;
	OhplGa4Sink mSink;
	OhplGa4Host mHost;
};

//----------------------------------------------

class iLuxPropLoader : public cEntityLoader_Object
{
public:
	iLuxPropLoader(const tString& asName);
	virtual ~iLuxPropLoader(){}

	void BeforeLoad(cXmlElement *apRootElem, const cMatrixf &a_mtxTransform,cWorld *apWorld, cResourceVarsObject *apInstanceVars){}
	void AfterLoad(cXmlElement *apRootElem, const cMatrixf &a_mtxTransform,cWorld *apWorld, cResourceVarsObject *apInstanceVars);
	
	virtual iLuxProp *CreateProp(const tString& asName, int alID, cLuxMap *apMap)=0;
	virtual void LoadVariables(iLuxProp *apProp, cXmlElement *apRootElem){}
	virtual void LoadInstanceVariables(iLuxProp *apProp, cResourceVarsObject *apInstanceVars){}

protected:
	float mfDefaultMaxFocusDistance;
	bool mbForceFullGameSave;
};

//----------------------------------------------

class cLuxProp_Button_SaveData : public iLuxProp_SaveData
{
	kSerializableClassInit(cLuxProp_Button_SaveData)
public:
	bool mbSwitchedOn;
	bool mbCanBeSwitchedOn;
	bool mbCanBeSwitchedOff;
};

class cLuxProp_Photocell_SaveData : public iLuxProp_SaveData
{
	kSerializableClassInit(cLuxProp_Photocell_SaveData)
public:
	bool mbLit;
	float mfLightLevel;
	float mfLightLevelCheckCount;
	float mfLightLevelOnLimit;
	float mfLightLevelOffLimit;
};

class cLuxProp_EmotionStone_SaveData : public iLuxProp_SaveData
{
	kSerializableClassInit(cLuxProp_EmotionStone_SaveData)
public:
	tString msDescCat;
	tString msDescEntry;
	tString msTextCat;
	tString msTextEntry;
	tString msSound;
};

class cLuxProp_OilBarrel_SaveData : public iLuxProp_SaveData
{
	kSerializableClassInit(cLuxProp_OilBarrel_SaveData)
public:
	bool mbAmountCalculated;
	float mfOilAmount;
};

//----------------------------------------------

class cLuxProp_Lever_SaveData : public iLuxProp_SaveData
{
	kSerializableClassInit(cLuxProp_Lever_SaveData)
public:
	int mlCurrentState;
	int mlStuckState;
	float mfMiddleAngleAmount;
	bool mbAutoMoveToAngle;
	int mlAutoMoveGoal;
	bool mbInteractionDisablesStuck;
};

class cLuxProp_Wheel_SaveData : public iLuxProp_SaveData
{
	kSerializableClassInit(cLuxProp_Wheel_SaveData)
public:
	float mfAngle;
	float mfPrevAngle;
	float mfLastToMax;
	float mfLastToMin;
	int mlCurrentState;
	int mlStuckState;
	float mfJointAngle;
	float mfPrevJointAngle;
	bool mbAutoMoving;
	float mfAutoMoveGoal;
	float mfMinLimit;
	float mfMaxLimit;
	bool mbMinLimitStuck;
	bool mbMaxLimitStuck;
	bool mbInteractionDisablesStuck;
	int mlSpinDir;
};

class cLuxProp_MultiSlider_SaveData : public iLuxProp_SaveData
{
	kSerializableClassInit(cLuxProp_MultiSlider_SaveData)
public:
	int mlCurrentState;
	int mlStuckState;
	bool mbInteractionDisablesStuck;
	tString msChangeStateCallback;
};

//----------------------------------------------

class cLuxProp_LevelDoor_SaveData : public iLuxProp_SaveData
{
	kSerializableClassInit(cLuxProp_LevelDoor_SaveData)
public:
	tString msMapFile;
	tString msStartPos;
	tString msTextEntry;

	bool mbLocked;
	tString msLockedSound;
	tString msLockedTextCat;
	tString msLockedTextEntry;

	bool mbShowStats;
};

class cLuxProp_Chest_SaveData : public iLuxProp_SaveData
{
	kSerializableClassInit(cLuxProp_Chest_SaveData)
public:
	bool mbLocked;
	int mlCoinsNeeded;
};

class cLuxChestJointData
{
public:
	iPhysicsJointHinge *mpHingeJoint;
	iPhysicsBody *mpChildBody;
	float mfMaxAngle;
};

class cLuxPropRs;
class cLuxChestMessageCallback : public iLuxMessageCallback
{
public:
	cLuxChestMessageCallback(cLuxPropRs *apChest) : mpChest(apChest) {}
	virtual ~cLuxChestMessageCallback(){}
	void OnPress(bool abYes);
private:
	cLuxPropRs *mpChest;
};

class cLuxProp_MoveObject_SaveData : public iLuxProp_SaveData
{
	kSerializableClassInit(cLuxProp_MoveObject_SaveData)
public:
	cVector3f mvAngularOffsetPos;
	bool mbUseAngularLocalOffset;
	bool mbAutoMoveReachedGoal;
};

class cLuxProp_SwingDoor_SaveData : public iLuxProp_SaveData
{
	kSerializableClassInit(cLuxProp_SwingDoor_SaveData)
public:
	bool mbLocked;
	bool mbBroken;
	bool mbClosed;

	int mlBrokenEntityID;

	bool mbDisableBreakable;
	bool mbDisableAutoClose;

	int mlCurrentMeshEntity;

	float mfGoalOpenAmount;
	bool mbOpeningTowardsMaxAngle;
	float mfCurrentOpenAmount;
	float mfOpenSpeed;
	bool mbIsUpdatingOpenAmount;

	cEngineMeshEntity_SaveData mDamageMesh1;
	cEngineMeshEntity_SaveData mDamageMesh2;
};

class cLuxProp_Lamp_SaveData : public iLuxProp_SaveData
{
	kSerializableClassInit(cLuxProp_Lamp_SaveData)
public:
	bool mbLit;
	bool mbLightConnectionSetup;

	tString msConnectionLight;
	float mfConnectionLightAmount;
	bool mbConnectionLightUseOnColor;
	bool mbConnectionLightUseSpec;
};

class cLuxProp_Item_SaveData : public iLuxProp_SaveData
{
	kSerializableClassInit(cLuxProp_Item_SaveData)
public:
	tString msVal;
	tString msExtraVal;
	int mlSpawnContainerID;
	float mfAmount;
	tString msSubItemTypeName;
};

class cLuxPropRs : public iLuxProp
{
typedef iLuxProp super_class;
friend class cLuxPropLoaderRs;
public:
	cLuxPropRs(const tString &asName, int alID, cLuxMap *apMap, eLuxPropType aPropType);
	virtual ~cLuxPropRs();
	friend class cLuxChestMessageCallback;

	bool CanInteract(iPhysicsBody *apBody);
	bool OnInteract(iPhysicsBody *apBody, const cVector3f &avPos);
	eLuxFocusCrosshair GetFocusCrosshair(iPhysicsBody *apBody, const cVector3f &avPos);
	tWString GetFocusText();
	void OnSetupAfterLoad(cWorld *apWorld);
	void UpdatePropSpecific(float afTimeStep);
	void OnResetProperties();
	void ImplementedOnSetActive(bool abX);
	void OnHealthChange();
	cMeshEntity* GetEffectMeshEntity();
	cLuxInteractData_Grab* GetGrabData(){ return GetPropType() == eLuxPropType_Lamp ? &mGrabData : NULL;}
	float OnInteractDebugDraw(cGuiSet *apSet,iFontData *apFont, float afStartY);
	void OnConnectionStateChange(iLuxEntity *apEntity, int alState);
	void Ga4ApplyOp(const OhplGa4Op &aOp);

	cLuxInteractData_Slide* GetSlideData(){ return GetPropType() == eLuxPropType_MultiSlider ? &mSlideData : NULL;}
	iLuxInteractData_RotateBase* GetMoveBaseData()
	{
		if(GetPropType() == eLuxPropType_Lever) return &mLeverData;
		if(GetPropType() == eLuxPropType_Chest || GetPropType() == eLuxPropType_SwingDoor) return &mDoorData;
		return GetPropType() == eLuxPropType_Wheel ? static_cast<iLuxInteractData_RotateBase*>(&mWheelData) : NULL;
	}

	//Button
	void SetSwitchedOn(bool abX, bool abUseEffects);
	void SetCanBeSwitchedOn(bool abX);
	void SetCanBeSwitchedOff(bool abX);

	//Lever, wheel, multi slider
	void SetStuckState(int alState, bool abEffects);
	void SetInteractionDisablesStuck(bool abX);
	int GetLeverState();
	void SetAngle(float afX, bool abAutoMoveToAngle);
	float GetMinLimit();
	float GetMaxLimit();
	void SetChangeStateCallback(const tString &asCallback);

	void SetClosed(bool abClosed, bool abEffects);
	bool GetClosed();
	int GetDoorState();
	void SetDisableAutoClose(bool abX);
	bool GetDisableAutoClose();
	void SetCurrentDamageLevel(int alX);
	bool IsBroken();
	void SetOpenAmount(float afOpenAmount, float afDuration, bool abGoTowardsMaxAngle);

	void SetLit(bool abX, bool abUseEffects);
	bool GetLit();
	bool CanBeIgnitByPlayer();
	void FadeTo(float afR, float afG, float afB, float afA, float afRadius, float afTime);
	void SetCanBeLitByPlayer(bool abX);
	void SetupSaveData(iLuxEntity_SaveData *apSaveData);

	void SetLocked(bool abLocked, bool abEffects=false);
	void MoveToState(float afState, float afAcc, float afMaxSpeed, float afSlowdownDist, bool abResetSpeed);
	void MoveToState(float afState);
	void SetAngularOffsetPos(const cVector3f& avWorldPos);
	float GetMoveState();
	void OnStartMove();

	bool GetLocked();
	int ChestCoinsNeeded(){ return ohpl_prs_chest_coins(mpRs, false, 0); }
	void SetLockedSound(const tString& asSound);
	void SetLockedText(const tString& asCat, const tString& asEntry);

	eLuxItemType GetItemType();
	float GetAmount();
	int GetSpawnContainerID();
	void SetSpawnContainerID(int alX);
	tString GetStringVal();
	tString GetImageFile();
	tString GetPickSound();
	tString GetSubItemTypeName();
	const unsigned char *RsStrData(int alSlot, size_t *apLen){ return ohpl_prs_str(mpRs, alSlot, apLen); }

	iLuxEntity_SaveData* CreateSaveData();
	void SaveToSaveData(iLuxEntity_SaveData* apSaveData);
	void LoadFromSaveData(iLuxEntity_SaveData* apSaveData);

private:
	tString RsStr(int alSlot);
	bool IsJoint();
	void SetupLampLightConnection();
	void SetDoorBodiesActive(bool abActive);
	void SetupDamageMeshes(cWorld *apWorld);
	bool Ga4DoorOp(const OhplGa4Op &aOp);
	static bool HostHardMode(void *apCtx);
	static float HostLampOil(void *apCtx);
	static float HostTotalOil(void *apCtx);
	static void HostBounds(void *apCtx, float *apSize, float *apCenter);
	static float HostLightAt(void *apCtx, const float *apPos);
	static bool HostIllumination(void *apCtx, float *apOut);

	OhplPropRs *mpRs;
	cLuxInteractData_Lever mLeverData;
	cLuxInteractData_Wheel mWheelData;
	cLuxInteractData_Slide mSlideData;
	cLuxInteractData_SwingDoor mDoorData;
	cLuxInteractData_Grab mGrabData;
	cMeshEntity *mpDamageMeshEntity[3];
	std::vector<cLuxChestJointData> mvChestJoints;
	cLuxChestMessageCallback *mpMessageCallback;
};

class cLuxPropLoaderRs : public iLuxPropLoader
{
public:
	cLuxPropLoaderRs(const tString& asName, eLuxPropType aPropType);

	iLuxProp *CreateProp(const tString& asName, int alID, cLuxMap *apMap);
	void LoadVariables(iLuxProp *apProp, cXmlElement *apRootElem);
	void LoadInstanceVariables(iLuxProp *apProp, cResourceVarsObject *apInstanceVars);

private:
	eLuxPropType mPropType;
};

//----------------------------------------------


#endif // LUX_PROP_H
