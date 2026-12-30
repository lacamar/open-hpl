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

#include "LuxArea.h"
#include "RustLuxMap.h"
#include "RustLuxMapA13.h"

#include "LuxMap.h"
#include "LuxMapHandler.h"
#include "LuxProp.h"
#include "LuxBase.h"
#include "LuxPlayer.h"
#include "LuxPlayerState.h"
#include "LuxHelpFuncs.h"
#include "LuxMessageHandler.h"
#include "LuxMapHandler.h"

//////////////////////////////////////////////////////////////////////////
// CONSTRUCTORS
//////////////////////////////////////////////////////////////////////////

//-----------------------------------------------------------------------

iLuxArea::iLuxArea(const tString &asName, int alID, cLuxMap *apMap, eLuxAreaType aAreaType) : iLuxEntity(asName, alID, apMap, eLuxEntityType_Area),
	mAreaType(aAreaType), mA7(ohpl_a7_area_open(apMap->GetA7(), aAreaType)), mpA7Area(mA7.area), mpBody(*reinterpret_cast<iPhysicsBody**>(mA7.body))
{
}

iLuxArea::~iLuxArea()
{
	ohpl_a7_area_close(GetMap()->GetA7(), mpA7Area, this);
}

//-----------------------------------------------------------------------

//////////////////////////////////////////////////////////////////////////
// SAVE DATA STUFF
//////////////////////////////////////////////////////////////////////////

//-----------------------------------------------------------------------

kSerializeRustClassV(iLuxArea_SaveData, iLuxEntity_SaveData)


//-----------------------------------------------------------------------

iLuxEntity* iLuxArea_SaveData::CreateEntity(cLuxMap *apMap)
{
	iLuxArea *pArea = CreateArea(apMap);
	apMap->AddEntity(pArea);

	return pArea;
}

//-----------------------------------------------------------------------

void iLuxArea::SetupSaveData(iLuxEntity_SaveData *apSaveData)
{
	super_class::SetupSaveData(apSaveData);
	ohpl_a7_area_reattach(mpA7Area, GetMap()->GetA7());
}


//////////////////////////////////////////////////////////////////////////
// RUST-BACKED AREAS
//////////////////////////////////////////////////////////////////////////

// Member order is the layout rust/src/luxsave/layout_ar.rs mirrors.
class cLuxArea_Liquid_SaveData : public iLuxArea_SaveData
{
	kSerializableClassInit(cLuxArea_Liquid_SaveData)
public:
	iLuxArea* CreateArea(cLuxMap *apMap){ return hplNew(cLuxAreaRs, (msName, mlID, apMap, eLuxAreaType_Liquid)); }

	float mfDensity;
	float mfLinearViscosity;
	float mfAngularViscosity;
	tString msPhysicsMaterial;
	bool mbHasWaves;
	float mfWaveAmp;
	float mfWaveFreq;
	float mfPlayerSpeedMul;
	float mfMaxWaveDistanceSqr;
	float mfTimeCount;
};

class cLuxArea_Sticky_SaveData : public iLuxArea_SaveData
{
	kSerializableClassInit(cLuxArea_Sticky_SaveData)
public:
	iLuxArea* CreateArea(cLuxMap *apMap){ return hplNew(cLuxAreaRs, (msName, mlID, apMap, eLuxAreaType_Sticky)); }

	tString msAttachFunction;
	tString msDetachFunction;
	tString msAttachSound;
	tString msDetachSound;
	tString msAttachPS;
	tString msDetachPS;
	bool mbCanDetach;
	float mfPoseTime;
	bool mbCheckCenterInArea;
	tString msAttachableBodyName;
	int mlAttachedEntityID;
	int mlAttachedBodyID;
	float mfAttachedBodyMass;
	bool mbAttachedBodyGravity;
	bool mbAttachedEntityFullGameSaved;
	float mfSetMtxTime;
};

class cLuxArea_SlimeDamage_SaveData : public iLuxArea_SaveData
{
	kSerializableClassInit(cLuxArea_SlimeDamage_SaveData)
public:
	iLuxArea* CreateArea(cLuxMap *apMap){ return hplNew(cLuxAreaRs, (msName, mlID, apMap, eLuxAreaType_SlimeDamage)); }

	int mlSlimeType;
	float mfMinCheckAttackTime;
	float mfMaxCheckAttackTime;
	bool mbDisableAfterAttack;
	tString msCallback;
	float mfCheckCollisionCount;
	tString msAttackSound;
	tString msAttackPS;
	float mfMinAttackDamage;
	float mfMaxAttackDamage;
	float mfScreenShakeAmount;
};

class cLuxArea_Insanity_SaveData : public iLuxArea_SaveData
{
	kSerializableClassInit(cLuxArea_Insanity_SaveData)
public:
	iLuxArea* CreateArea(cLuxMap *apMap){ return hplNew(cLuxAreaRs, (msName, mlID, apMap, eLuxAreaType_Insanity)); }

	bool mbAutoDisable;
};

class cLuxArea_Flashback_SaveData : public iLuxArea_SaveData
{
	kSerializableClassInit(cLuxArea_Flashback_SaveData)
public:
	iLuxArea* CreateArea(cLuxMap *apMap){ return hplNew(cLuxAreaRs, (msName, mlID, apMap, eLuxAreaType_Flashback)); }

	tString msFlashbackFile;
	tString msCallback;
};

class cLuxArea_Script_SaveData : public iLuxArea_SaveData
{
	kSerializableClassInit(cLuxArea_Script_SaveData)
public:
	iLuxArea* CreateArea(cLuxMap *apMap){ return hplNew(cLuxAreaRs, (msName, mlID, apMap, eLuxAreaType_Script)); }

	bool mbItemInteraction;
};

class cLuxArea_Sign_SaveData : public iLuxArea_SaveData
{
	kSerializableClassInit(cLuxArea_Sign_SaveData)
public:
	iLuxArea* CreateArea(cLuxMap *apMap){ return hplNew(cLuxAreaRs, (msName, mlID, apMap, eLuxAreaType_Sign)); }

	tString msTextCat;
	tString msTextEntry;
};

class cLuxArea_Examine_SaveData : public iLuxArea_SaveData
{
	kSerializableClassInit(cLuxArea_Examine_SaveData)
public:
	iLuxArea* CreateArea(cLuxMap *apMap){ return hplNew(cLuxAreaRs, (msName, mlID, apMap, eLuxAreaType_Examine)); }

	tString msDescCat;
	tString msDescEntry;
	tString msDescInsaneCat;
	tString msDescInsaneEntry;
	tString msSound;
	tString msInsaneSound;
};

class cLuxArea_Ladder_SaveData : public iLuxArea_SaveData
{
	kSerializableClassInit(cLuxArea_Ladder_SaveData)
public:
	iLuxArea* CreateArea(cLuxMap *apMap){ return hplNew(cLuxAreaRs, (msName, mlID, apMap, eLuxAreaType_Ladder)); }

	tString msMaterial;
};

kSerializeRustClassP(cLuxArea_Script_SaveData, iLuxArea_SaveData)
kSerializeRustClassP(cLuxArea_Sign_SaveData, iLuxArea_SaveData)
kSerializeRustClassP(cLuxArea_Examine_SaveData, iLuxArea_SaveData)
kSerializeRustClassP(cLuxArea_Ladder_SaveData, iLuxArea_SaveData)
kSerializeRustClassP(cLuxArea_Liquid_SaveData, iLuxArea_SaveData)
kSerializeRustClassP(cLuxArea_Sticky_SaveData, iLuxArea_SaveData)
kSerializeRustClassP(cLuxArea_SlimeDamage_SaveData, iLuxArea_SaveData)
kSerializeRustClassP(cLuxArea_Insanity_SaveData, iLuxArea_SaveData)
kSerializeRustClassP(cLuxArea_Flashback_SaveData, iLuxArea_SaveData)

static OhplA13A AreaCall(int alMethod, iLuxEntity *apEntity, OhplA7Area *apArea, void *apData = NULL, void *apExtra = NULL, int alIdx = 0, float afStep = 0)
{
	OhplA13A io = {};
	io.p[0] = reinterpret_cast<uintptr_t>(apData);
	io.p[1] = reinterpret_cast<uintptr_t>(apExtra);
	io.i[0] = alIdx;
	io.f[0] = afStep;
	io.s[0].p = reinterpret_cast<const unsigned char*>(apEntity->GetName().data());
	io.s[0].n = apEntity->GetName().size();
	ohpl_a7_area_call(alMethod, apArea, apEntity, &io);
	return io;
}

static tString ToString(const OhplA13S &aStr)
{
	return tString(reinterpret_cast<const char*>(aStr.p), aStr.n);
}

cLuxAreaRs::cLuxAreaRs(const tString &asName, int alID, cLuxMap *apMap, eLuxAreaType aAreaType) : iLuxArea(asName, alID, apMap, aAreaType)
{
	AreaCall(kOhplA7mInit, this, mpA7Area);
}

tString cLuxAreaRs::Str(size_t alIdx)
{
	return ToString(AreaCall(kOhplA7mStr, this, mpA7Area, NULL, NULL, (int)alIdx).rs[0]);
}

bool cLuxAreaRs::CanInteract(iPhysicsBody *apBody)
{
	return AreaCall(kOhplA7mCanInteract, this, mpA7Area).i[0] != 0;
}

eLuxFocusCrosshair cLuxAreaRs::GetFocusCrosshair(iPhysicsBody *apBody, const cVector3f &avPos)
{
	return (eLuxFocusCrosshair)AreaCall(kOhplA7mCrosshair, this, mpA7Area).i[0];
}

tWString cLuxAreaRs::GetFocusText()
{
	OhplA13A io = AreaCall(kOhplA7mFocusText, this, mpA7Area);
	if(io.i[0] == 0) return _W("");
	return kTranslate(ToString(io.rs[0]), ToString(io.rs[1]));
}

bool cLuxAreaRs::OnInteract(iPhysicsBody *apBody, const cVector3f &avPos)
{
	return AreaCall(kOhplA7mOnInteract, this, mpA7Area).i[0] != 0;
}

cVector3f cLuxAreaRs::GetStartRotation()
{
	OhplA13A io = AreaCall(kOhplA7mStartRotation, this, mpA7Area);
	if(io.i[0]) Error("Error in GetAngle 3D code! ARGHHH run in terror\n");
	return cVector3f(io.f[0], io.f[1], io.f[2]);
}

void cLuxAreaRs::OnUpdate(float afTimeStep)
{
	AreaCall(kOhplA7mUpdate, this, mpA7Area, NULL, GetMap()->GetA7(), 0, afTimeStep);
}

void cLuxAreaRs::StickyDetach()
{
	AreaCall(kOhplA7mDetach, this, mpA7Area, NULL, GetMap()->GetA7());
}

iLuxEntity_SaveData* cLuxAreaRs::CreateSaveData()
{
	switch(GetAreaType())
	{
	case eLuxAreaType_Script: return hplNew(cLuxArea_Script_SaveData, ());
	case eLuxAreaType_Sign: return hplNew(cLuxArea_Sign_SaveData, ());
	case eLuxAreaType_Examine: return hplNew(cLuxArea_Examine_SaveData, ());
	case eLuxAreaType_Ladder: return hplNew(cLuxArea_Ladder_SaveData, ());
	case eLuxAreaType_Liquid: return hplNew(cLuxArea_Liquid_SaveData, ());
	case eLuxAreaType_Sticky: return hplNew(cLuxArea_Sticky_SaveData, ());
	case eLuxAreaType_Insanity: return hplNew(cLuxArea_Insanity_SaveData, ());
	case eLuxAreaType_Flashback: return hplNew(cLuxArea_Flashback_SaveData, ());
	default: return hplNew(cLuxArea_SlimeDamage_SaveData, ());
	}
}

void cLuxAreaRs::SaveToSaveData(iLuxEntity_SaveData* apSaveData)
{
	super_class::SaveToSaveData(apSaveData);
	AreaCall(kOhplA7mSave, this, mpA7Area, apSaveData);
}

void cLuxAreaRs::LoadFromSaveData(iLuxEntity_SaveData* apSaveData)
{
	super_class::LoadFromSaveData(apSaveData);
	AreaCall(kOhplA7mLoad, this, mpA7Area, apSaveData, GetMap()->GetWorld());
}

//////////////////////////////////////////////////////////////////////////
// ROPE
//////////////////////////////////////////////////////////////////////////

kSerializeRustClassP(cLuxRope_SaveData, iLuxEntity_SaveData)

iLuxEntity* cLuxRope_SaveData::CreateEntity(cLuxMap *apMap)
{
	cLuxRope *pRope = hplNew(cLuxRope, (msName, mlID,apMap));
	apMap->AddEntity(pRope);

	return pRope;
}

cLuxRope::cLuxRope(const tString& asName, int alID, cLuxMap *apMap)  : iLuxEntity(asName,alID,apMap, eLuxEntityType_Rope),
	mA7(ohpl_a7_area_open(apMap->GetA7(), -1)), mpA7Area(mA7.area),
	mR(*static_cast<OhplA7Rope*>(mA7.pod)),
	mpRope(NULL),
	mpRopeGfx(NULL)
{
}

cLuxRope::~cLuxRope()
{
	if(mpRopeGfx)
	{
		GetMap()->GetWorld()->DestroyRopeEntity(mpRopeGfx);
	}
	if(mpRope)
	{
		GetMap()->GetPhysicsWorld()->DestroyRope(mpRope);
	}
	ohpl_a7_area_close(GetMap()->GetA7(), mpA7Area, this);
}

tString cLuxRope::Str(size_t alIdx)
{
	return ToString(AreaCall(kOhplA7mStr, this, mpA7Area, NULL, NULL, (int)alIdx).rs[0]);
}

void cLuxRope::AfterWorldLoad()
{
	int lRopeAction = ohpl_ga5_rope_after_world(mR.ropeCreated, mpRopeGfx==NULL && mpRope==NULL);
	if(lRopeAction != kOhplGa5RopeCreate)
	{
		if(lRopeAction == kOhplGa5RopeRelink)
		{
			mpRope = GetMap()->GetPhysicsWorld()->GetRopeFromUniqueID(GetID());
			if(mpRope==NULL) Error("Cannot find rope physics entity with ID %d for lux rope '%s'\n", GetID(), GetName().c_str());

			mpRopeGfx = GetMap()->GetWorld()->GetRopeEntityFromUniqueID(GetID());
			if(mpRopeGfx==NULL) Error("Cannot find rope gfx entity with ID %d for lux rope '%s'\n", GetID(), GetName().c_str());
		}

		return;
	}

	mR.ropeCreated = true;

	tString sEndPosNode = Str(kOhplA7sRopeEndPosNode);
	cLuxNode_Pos *pPosNode = GetMap()->GetPosNode(sEndPosNode);
	if(pPosNode == NULL)
	{
		Error("Could not find end pos '%s' for rope '%s'\n", sEndPosNode.c_str(), GetName().c_str());
		return;
	}

	cVector3f vEndPos = pPosNode->GetPosition();
	mR.endPos.x = vEndPos.x; mR.endPos.y = vEndPos.y; mR.endPos.z = vEndPos.z;

	tString sStartBody = Str(kOhplA7sRopeStartBody);
	tString sEndBody = Str(kOhplA7sRopeEndBody);
	iPhysicsBody *pStartBody = NULL;
	if(sStartBody != "") pStartBody = GetBody(sStartBody);

	iPhysicsBody *pEndBody = NULL;
	if(sEndBody != "") pEndBody = GetBody(sEndBody);

	mpRope = GetMap()->GetPhysicsWorld()->CreateRope(GetName(), cVector3f(mR.startPos.x, mR.startPos.y, mR.startPos.z), vEndPos);

	mpRope->SetMinTotalLength(mR.minTotalLength);
	mpRope->SetMaxTotalLength(mR.maxTotalLength);
	mpRope->SetSegmentLength(mR.segmentLength);
	mpRope->SetDamping(mR.damping);
	mpRope->SetStrength(mR.strength);
	mpRope->SetStiffness(mR.stiffness);
	mpRope->SetMotorSound(Str(kOhplA7sRopeSound));
	mpRope->SetMotorSoundStartSpeed(mR.soundStartSpeed);
	mpRope->SetMotorSoundStopSpeed(mR.soundStopSpeed);
	mpRope->SetAutoMoveActive(mR.autoMove);
	mpRope->SetAutoMoveAcc(mR.autoMoveAcc);
	mpRope->SetAutoMoveMaxSpeed(mR.autoMoveMaxSpeed);

	mpRope->SetUniqueID(GetID());

	if(pStartBody!=NULL)
	{
		mpRope->SetAttachedStartBody(pStartBody);
		if(pStartBody->GetMass() != 0)
			mpRope->GetStartParticle()->SetInvMass(1.0f);
	}

	if(pEndBody!=NULL)
	{
		mpRope->SetAttachedEndBody(pEndBody);
	}

	cResources *pResources = gpBase->mpEngine->GetResources();

	int lMaxSegments = ohpl_ga5_rope_max_segments(mR.maxTotalLength, mR.segmentLength);
	mpRopeGfx = GetMap()->GetWorld()->CreateRopeEntity(GetName(), mpRope, lMaxSegments);

	mpRopeGfx->SetMaterial(pResources->GetMaterialManager()->CreateMaterial(Str(kOhplA7sRopeMaterial)));
	mpRopeGfx->SetRadius(mR.radius);
	mpRopeGfx->SetLengthTileAmount(mR.lengthTileAmount);
	mpRopeGfx->SetLengthTileSize(mR.lengthTileSize);

	mpRopeGfx->SetUniqueID(GetID());
}

iPhysicsBody* cLuxRope::GetBody(const tString& asName)
{
	iPhysicsBody *pBody = GetMap()->GetPhysicsWorld()->GetBody(asName);
	if(pBody==NULL)
	{
		iLuxEntity *pEntity = GetMap()->GetEntityByName(asName, eLuxEntityType_Prop);
		if(pEntity==NULL)
		{
			Error("Could not find body or entity with the name '%s'\n", asName.c_str());
			return NULL;
		}
		pBody = static_cast<iLuxProp*>(pEntity)->GetMainBody();
	}
	return pBody;
}

void cLuxRope::SaveToSaveData(iLuxEntity_SaveData* apSaveData)
{
	super_class::SaveToSaveData(apSaveData);
	AreaCall(kOhplA7mSave, this, mpA7Area, apSaveData);
}

void cLuxRope::LoadFromSaveData(iLuxEntity_SaveData* apSaveData)
{
	super_class::LoadFromSaveData(apSaveData);
	AreaCall(kOhplA7mLoad, this, mpA7Area, apSaveData);
}
