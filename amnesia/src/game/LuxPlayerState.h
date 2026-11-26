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

#ifndef LUX_PLAYER_STATE_H
#define LUX_PLAYER_STATE_H

//----------------------------------------------

#include "LuxBase.h"
#include "LuxTypes.h"
#include "RustLuxPlayer.h"
#include "RustLuxPlayerA3.h"

//----------------------------------------------

class cLuxPlayer;
class iLuxProp;
class cLuxMap;
class cLuxInventory_Item;
class cLuxAreaRs;

//----------------------------------------------

class cLuxPlayerStateVars
{
public:
	static void SetupHandObject(const tString& asHandObject){ msHandObject = asHandObject; }
	static void SetupInteraction(iPhysicsBody *apBody, const cVector3f &avInteractPos);
	static void SetupUseItem(cLuxInventory_Item *apItem){mpInventoryItem = apItem; }
	static void SetupLadder(cLuxAreaRs *apLadder, const cVector3f &avStartPos){mpLadder = apLadder; mvLadderStartPos = avStartPos;}

	///////////////////////
	//Ladder
	static cLuxAreaRs *mpLadder;
	static cVector3f mvLadderStartPos;
	
	///////////////////////
	//Interaction
	static tString msHandObject;

	///////////////////////
	//Use item
	static cLuxInventory_Item *mpInventoryItem;

	///////////////////////
	//General
	static cVector3f mvInteractPos;
	
	static iPhysicsBody *mpInteractBody;
	static iLuxProp *mpInteractProp;
};


//----------------------------------------------

class iLuxPlayerState_SaveData : public iSerializable
{
	kSerializableClassInit(iLuxPlayerState_SaveData)
public:
	virtual ~iLuxPlayerState_SaveData(){}

	int mlPreviousState;
};

//----------------------------------------------

class iLuxPlayerState
{
public:	
	iLuxPlayerState(cLuxPlayer *apPlayer, eLuxPlayerState aType, OhplA3Base *apA3);
	virtual ~iLuxPlayerState();

	virtual void OnEnterState(eLuxPlayerState aPrevState)=0;
	virtual void OnLeaveState(eLuxPlayerState aNewState)=0;

	virtual void OnMapEnter(cLuxMap *apMap){}
	virtual void OnMapLeave(cLuxMap *apMap){}

	virtual void Update(float afTimeStep)=0;
	virtual void PostUpdate(float afTimeStep){}
	virtual void OnDraw(cGuiSet *apGuiSet ,float afFrameTime){}

	virtual bool OnDoAction(eLuxPlayerAction aAction,bool abPressed)=0;
	
	virtual void OnScroll(float afAmount){}

	virtual bool OnMove(eCharDir aDir, float afMul){return true;}

	virtual bool OnAddYaw(float afAmount){ return true;}
	virtual bool OnAddPitch(float afAmount){ return true;}

	virtual bool OnRun(bool abPressed){ return true;}
	virtual bool OnCrouch(bool abPressed){ return true;}
	virtual bool OnJump(bool abPressed){ return true;}

	virtual cGuiGfxElement* GetCrosshair(){ return mpDefaultCrosshairGfx;}
	virtual bool OnDrawCrossHair(cGuiGfxElement *apGfx, const cVector3f& avPos, const cVector2f &avSize){ return true;}

	virtual void OnSaveBody(iPhysicsBody *apBody, float &afMass, bool &abCollideCharacter){}
	virtual bool AllowBuoyancy(iPhysicsBody *apBody){ return true;}
	virtual void OnDestroyEntity(iLuxEntity *apEntity){}
	virtual void OnAttachBodyToStickyArea(iPhysicsBody *apBody){}

	virtual float DrawDebug(cGuiSet *apSet,iFontData *apFont,float afStartY)=0;

	virtual bool AllowPlayerMenus(){ return true;}
	virtual bool AllowLantern(){ return true;}
	
	virtual void RenderSolid(cRendererCallbackFunctions* apFunctions){}
	virtual void RenderTrans(cRendererCallbackFunctions* apFunctions){}

	void SetPreviousState(eLuxPlayerState aState) { mPreviousState = aState; }

	static int32_t A3Host(void *apCtx, uint32_t alOp, OhplA3Io *apIo);
	OhplA3Host A3HostTable(){ OhplA3Host h = {this, A3Host}; return h; }

	/////////////////////////////////
	//Save data stuff
	virtual bool IsSaved()=0;
	virtual iLuxPlayerState_SaveData* CreateSaveData()=0;
	
	virtual void SaveToSaveData(iLuxPlayerState_SaveData* apSaveData);
	virtual void LoadFromSaveDataBeforeEnter(cLuxMap *apMap,iLuxPlayerState_SaveData* apSaveData);
	virtual void LoadFromSaveDataAfterEnter(cLuxMap *apMap, iLuxPlayerState_SaveData* apSaveData);

protected:
	OhplA3Base *mpA3;
	eLuxPlayerState mType; 
	cLuxPlayer *mpPlayer;

	cGuiGfxElement* mpDefaultCrosshairGfx;
	cGuiGfxElement* mpSimpleInteractCrosshairGfx;
	std::vector<cGuiGfxElement*> mvFocusCrosshairGfx;

	eLuxPlayerState mPreviousState;
};

//----------------------------------------------



//----------------------------------------------

class iLuxPlayerState_DefaultBase_SaveData : public iLuxPlayerState_SaveData
{
	kSerializableClassInit(iLuxPlayerState_DefaultBase_SaveData)
public:

};

class cLuxPlayerState_Normal_SaveData : public iLuxPlayerState_DefaultBase_SaveData
{
	kSerializableClassInit(cLuxPlayerState_Normal_SaveData)
public:

};

class cLuxPlayerState_HandObject_SaveData : public iLuxPlayerState_DefaultBase_SaveData
{
	kSerializableClassInit(cLuxPlayerState_HandObject_SaveData)
public:

};

class cLuxPlayerState_UseItem_SaveData : public iLuxPlayerState_DefaultBase_SaveData
{
	kSerializableClassInit(cLuxPlayerState_UseItem_SaveData)
public:

};

class iLuxPlayerState_Interact_SaveData : public iLuxPlayerState_SaveData
{
	kSerializableClassInit(iLuxPlayerState_Interact_SaveData)
public:
	int mlCurrentPropId;
	int mlCurrentBodyId;
	cVector3f mvCurrentFocusPos;
};

class cLuxPlayerState_InteractGrab_SaveData : public iLuxPlayerState_Interact_SaveData
{
	kSerializableClassInit(cLuxPlayerState_InteractGrab_SaveData)
public:
	cMatrixf m_mtxBodyRotation;
	cVector3f mvLocalBodyOffset;
	float mfDepth;
	float mfMaxDistance;
};

class cLuxPlayerState_InteractPush_SaveData : public iLuxPlayerState_Interact_SaveData
{
	kSerializableClassInit(cLuxPlayerState_InteractPush_SaveData)
public:

};

class cLuxPlayerState_InteractSlide_SaveData : public iLuxPlayerState_Interact_SaveData
{
	kSerializableClassInit(cLuxPlayerState_InteractSlide_SaveData)
public:
};

class iLuxPlayerState_InteractRotateBase_SaveData : public iLuxPlayerState_Interact_SaveData
{
	kSerializableClassInit(iLuxPlayerState_InteractRotateBase_SaveData)
public:

};

class cLuxPlayerState_InteractSwingDoor_SaveData : public iLuxPlayerState_InteractRotateBase_SaveData
{
	kSerializableClassInit(cLuxPlayerState_InteractSwingDoor_SaveData)
public:

};

class cLuxPlayerState_InteractLever_SaveData : public iLuxPlayerState_InteractRotateBase_SaveData
{
	kSerializableClassInit(cLuxPlayerState_InteractLever_SaveData)
public:

};

class cLuxPlayerState_InteractWheel_SaveData : public iLuxPlayerState_InteractRotateBase_SaveData
{
	kSerializableClassInit(cLuxPlayerState_InteractWheel_SaveData)
public:

};

class cLuxPlayerState_Ladder_SaveData : public iLuxPlayerState_SaveData
{
	kSerializableClassInit(cLuxPlayerState_Ladder_SaveData)
public:
	int mlState;
	cVector3f mvStartPosition;

	int mlLadderID;

	float mfTimeCount;

	cVector3f mvCharPosition;

	cVector3f mvGoalPos;
	cVector3f mvGoalRot;

	cVector3f mvPosAdd;
	cVector3f mvRotAdd;

	float mfMoveMul;

	float mfUpSpeed;
	float mfDownSpeed;

	float mfStepLength;
	float mfStepCount;
	bool mbPlayedSound;

	float mfPitchMaxLimit;
	float mfPitchMinLimit;

	float mfLeaveAtTopCount;

	bool mbLanternDrawn;
};

//----------------------------------------------

class OhplA3Store
{
protected:
	explicit OhplA3Store(eLuxPlayerState aType);
	OhplA3Base *Base(){ return reinterpret_cast<OhplA3Base*>(mBuf); }
	template<class T> T &Pod(){ return *reinterpret_cast<T*>(mBuf); }
private:
	alignas(16) unsigned char mBuf[sizeof(OhplA3Grab)];
};

//----------------------------------------------

class cLuxPlayerStateRs : private OhplA3Store, public iLuxPlayerState
{
public:
	cLuxPlayerStateRs(cLuxPlayer *apPlayer, eLuxPlayerState aType);
	virtual ~cLuxPlayerStateRs();

	void OnEnterState(eLuxPlayerState aPrevState);
	void OnLeaveState(eLuxPlayerState aNewState);
	void OnMapLeave(cLuxMap *apMap);
	void Update(float afTimeStep);
	void PostUpdate(float afTimeStep);
	void OnDraw(cGuiSet *apGuiSet, float afFrameTime);
	bool OnDoAction(eLuxPlayerAction aAction, bool abPressed);
	void OnScroll(float afAmount);
	bool OnMove(eCharDir aDir, float afMul);
	bool OnAddYaw(float afAmount);
	bool OnAddPitch(float afAmount);
	bool OnRun(bool abPressed);
	bool OnCrouch(bool abPressed);
	bool OnJump(bool abPressed);
	cGuiGfxElement* GetCrosshair();
	bool OnDrawCrossHair(cGuiGfxElement *apGfx, const cVector3f &avPos, const cVector2f &avSize);
	void OnSaveBody(iPhysicsBody *apBody, float &afMass, bool &abCollideCharacter);
	bool AllowBuoyancy(iPhysicsBody *apBody);
	void OnDestroyEntity(iLuxEntity *apEntity);
	void OnAttachBodyToStickyArea(iPhysicsBody *apBody);
	float DrawDebug(cGuiSet *apSet, iFontData *apFont, float afStartY);
	bool AllowPlayerMenus();
	bool AllowLantern();

	bool IsSaved();
	iLuxPlayerState_SaveData* CreateSaveData();
	void SaveToSaveData(iLuxPlayerState_SaveData *apSaveData);
	void LoadFromSaveDataBeforeEnter(cLuxMap *apMap, iLuxPlayerState_SaveData *apSaveData);
	void LoadFromSaveDataAfterEnter(cLuxMap *apMap, iLuxPlayerState_SaveData *apSaveData);

private:
	void SetupHeadTurnLimits();
};

//----------------------------------------------

#endif // LUX_PLAYER_STATE_H
