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

#include "LuxProp.h"

#include "LuxMap.h"
#include "LuxPlayer.h"
#include "LuxInteractConnections.h"
#include "LuxEffectHandler.h"
#include "LuxHelpFuncs.h"
#include "LuxMapHelper.h"
#include "LuxMessageHandler.h"
#include "LuxInventory.h"
#include "LuxHintHandler.h"
#include "LuxPlayerState.h"
#include "LuxMapHandler.h"
#include "LuxEffectRenderer.h"
#include "LuxCompletionCountHandler.h"
#include "LuxGlobalDataHandler.h"
#include "LuxArea.h"

void OhplA5PropDump(iLuxProp *apProp);
void OhplA5OnLoad();
void OhplA5Freeze(iLuxProp *apProp);
void OhplA5Seed(const std::string &asName);

#include <cstring>



//////////////////////////////////////////////////////////////////////////
// LOADER
//////////////////////////////////////////////////////////////////////////

//-----------------------------------------------------------------------

iLuxPropLoader::iLuxPropLoader(const tString& asName) : cEntityLoader_Object(asName)
{
	mfDefaultMaxFocusDistance = gpBase->mpGameCfg->GetFloat("Player_Interaction", "Default_DefaultMaxFocusDist",0);

	mbForceFullGameSave = false;
}

//-----------------------------------------------------------------------


void iLuxPropLoader::AfterLoad(cXmlElement *apRootElem, const cMatrixf &a_mtxTransform,cWorld *apWorld, cResourceVarsObject *apInstanceVars)
{
	cLuxMap *pMap = gpBase->mpCurrentMapLoading;
	if(pMap==NULL)	return;

	iLuxProp *pProp = CreateProp(mpEntity->GetName(), mlID,pMap);

	//////////////////////////////
	// Set data
	pProp->mpWorld = apWorld;
	pProp->Str(kOhplA5eStr_FileName) = msFileName;
	pProp->OnLoadTransformRef() = a_mtxTransform;
	pProp->OnLoadScaleRef() = mvScale;

	pProp->mvBodies = mvBodies;
	pProp->mvJoints = mvJoints;

	pProp->mvBodyExtraData = mvBodyExtraData;

	pProp->mvLights = mvLights;
	pProp->mvParticleSystems = mvParticleSystems;
	pProp->mvBillboards = mvBillboards;
	pProp->mvBeams = mvBeams;
	pProp->mvSoundEntities = mvSoundEntities;

	pProp->mpMeshEntity = mpEntity;

	//Set body userdata
	for(size_t i=0; i<mvBodies.size(); ++i)
	{
		iPhysicsBody *pBody = mvBodies[i];
		iLuxEntity *pEnt = pProp;
		pBody->SetUserData(pEnt);
	}

	//////////////////////////////
	// Load base properties
	OhplGa4BaseParams bp;
	{
		OhplGa4VarsAdapter vars(this);
		ohpl_a5e_load_base(pProp->mhState, vars.Vars(), &bp);
	}
	pProp->SetMaxFocusDistance(bp.max_focus_distance);
	if(mpEntity) mpEntity->SetVisible(pProp->S().show_mesh);

	gpBase->PreloadSound(tString(pProp->Str(kOhplA5eStr_MoveStartSound)));
	gpBase->PreloadSound(tString(pProp->Str(kOhplA5eStr_MoveStopSound)));
	gpBase->PreloadSound(tString(pProp->Str(kOhplA5eStr_MoveLoopSound)));

	//////////////////////////////
	// Load misc properties
	if(pProp->mpMeshEntity && pProp->mpMeshEntity->GetAnimationStateNum()>0 && bp.randomize_anim_start)
	{
		cAnimationState *pAnim = pProp->mpMeshEntity->GetAnimationState(0);
		float fLength = pAnim->GetLength();
		float fStartTime = cMath::RandRectf(0, fLength);

		pAnim->SetTimePosition(fStartTime);
	}

	//////////////////////////////
	// Load type specific properties
	LoadVariables(pProp, apRootElem);

	//////////////////////////////
	// Extra setup

	//If focus distance is still 0 or below, set it as default.
	if(pProp->GetMaxFocusDistance()<=0) pProp->SetMaxFocusDistance(mfDefaultMaxFocusDistance);

	pProp->SetupAfterLoad(apWorld);

	//Add to the current map
	pMap->AddEntity(pProp);

	pProp->SetActive(mbActive);

	///////////////////////////////
	// Instance vars
	if(apInstanceVars)
	{
		OhplGa4BaseInstance bi;
		{
			OhplGa4VarsAdapter inst(apInstanceVars);
			tString sCallback = pProp->GetCallbackFunc(), sConnChange = pProp->GetConnectionStateChangeCallback();
			inst.Slots(kOhplGa4Slot_ConnectedProp, pProp->mvConnectedProps)
				.Slot(kOhplGa4Slot_CallbackFunc, sCallback)
				.Slot(kOhplGa4Slot_ConnChange, sConnChange);
			tString sLookAt, sInteract;
			inst.Slot(kOhplGa4Slot_LookAt, sLookAt).Slot(kOhplGa4Slot_Interact, sInteract);
			ohpl_ga4_base_load_instance(inst.Vars(), mbForceFullGameSave, &bi);
			pProp->SetCallbackFunc(sCallback);
			pProp->SetConnectionStateChangeCallback(sConnChange);

			if(pProp->mpMeshEntity)
			{
				pProp->mpMeshEntity->SetRenderFlagBit(eRenderableFlag_ShadowCaster, bi.cast_shadows);
			}

			pProp->SetFullGameSave(bi.full_game_save);

			pProp->SetPlayerLookAtCallback(sLookAt, bi.look_at_auto_remove);
			pProp->SetPlayerInteractCallback(sInteract, bi.interact_auto_remove);

			pProp->SetStaticPhysics(bi.static_physics);
		}

		LoadInstanceVariables(pProp, apInstanceVars);
	}
}

//-----------------------------------------------------------------------

//////////////////////////////////////////////////////////////////////////
// CONSTRUCTORS
//////////////////////////////////////////////////////////////////////////

//-----------------------------------------------------------------------

iLuxProp::iLuxProp(const tString &asName, int alID, cLuxMap *apMap, eLuxPropType aPropType) : iLuxEntity(asName,alID,apMap, eLuxEntityType_Prop)
{
	OhplA5Seed(asName);
	mPropType = aPropType;

	mhState = ohpl_a5e_new(&mpState);

	mpAttachmentParent = NULL;

	SetInteractionDisabled(false);

	mpMainBody = NULL;

	mpMoveLoopSound = NULL;

    mpParentBone = NULL;
}

//-----------------------------------------------------------------------

iLuxProp::~iLuxProp()
{
	cWorld *pWorld = mpWorld;
	iPhysicsWorld *pPhysicsWorld = pWorld->GetPhysicsWorld();

	////////////////////
	// Attachment
	if(mpAttachmentParent && GetMap() && GetMap()->IsDeletingAllWorldEntities()==false)
	{
		mpAttachmentParent->RemoveAttachedProp(this);
		mpAttachmentParent = NULL;
	}
	for(tLuxProp_AttachedPropListIt it = mlstAttachedProps.begin(); it != mlstAttachedProps.end(); ++it)
	{
		//Map is currently deleting all 
		if(GetMap()->IsDeletingAllWorldEntities())
		{
			hplDelete(*it);
		}
		else
		{
			DestroyAttachedProp(*it);
		}
	}
	mlstAttachedProps.clear();


	////////////////////
	// Connections
	STLDeleteAll(mvInteractConnections);


	////////////////////
	// Move stuff
	if(mpMoveLoopSound && pWorld->SoundEntityExists(mpMoveLoopSound,S().move_loop_sound_id))
	{
		pWorld->DestroySoundEntity(mpMoveLoopSound);
	}
	

	////////////////////
	// Check if entity is used
	// TODO?

	////////////////////
	// Destroy physics
	{
		//Joints
		for(size_t i=0; i<mvJoints.size(); ++i)
		{
			iPhysicsJoint *pJoint = mvJoints[i];

			if(pJoint && pPhysicsWorld->JointExists(pJoint))
			{
				pPhysicsWorld->DestroyJoint(pJoint);
			}
		}

		//Bodies
		for(size_t i=0; i<mvBodies.size(); ++i)
		{
			iPhysicsBody *pBody = mvBodies[i];
				
			pWorld->GetPhysicsWorld()->DestroyBody(pBody);
		}
	}

	////////////////////
	// Destroy graphics
	{
		//Mesh entity
		if(mpMeshEntity) pWorld->DestroyMeshEntity(mpMeshEntity);

		//Lights
		for(size_t i=0; i<mvLights.size(); ++i) pWorld->DestroyLight(mvLights[i]);
		
		//Particle systems
		for(size_t i=0; i<mvParticleSystems.size(); ++i) 
		{
			cParticleSystem *pPS = mvParticleSystems[i];
			if(pPS && pWorld->ParticleSystemExists(pPS)) pPS->Kill();
		}

		//Billboards
		for(size_t i=0; i<mvBillboards.size(); ++i)	pWorld->DestroyBillboard(mvBillboards[i]);
		
		//Beams
		for(size_t i=0; i<mvBeams.size(); ++i)		pWorld->DestroyBeam(mvBeams[i]);
		
		//Sound entities
		for(size_t i=0; i<mvSoundEntities.size(); ++i) 	pWorld->DestroySoundEntity(mvSoundEntities[i]);
	}

	ohpl_a5e_free(mhState);
}

//-----------------------------------------------------------------------

//////////////////////////////////////////////////////////////////////////
// PUBLIC METHODS
//////////////////////////////////////////////////////////////////////////

//-----------------------------------------------------------------------


void iLuxProp::SetupAfterLoad(cWorld *apWorld)
{
	//////////////////////
	// Normal setup
	mvDefaultBodySettings.resize(mvBodies.size());
	for(size_t i=0; i<mvBodies.size(); ++i)
	{
		iPhysicsBody *pBody = mvBodies[i];
        
		mvDefaultBodySettings[i].mbCollideCharacter = pBody->GetCollideCharacter();
	}

	//Get the main body if any
	if(Str(kOhplA5eStr_MainBodyName) != "")
	{
		mpMainBody = (iPhysicsBody*)STLFindByName(mvBodies,GetName() + "_"+ Str(kOhplA5eStr_MainBodyName));
        if(mpMainBody == NULL)
		{
			Warning("Could not find main physics body '%s'\n", GetName().c_str());
		}
	}
	
	///////////////////////
	// Set body data
	mvBodyData.resize(mvBodies.size());
	for(size_t i=0; i<mvBodyData.size(); ++i)
	{
		mvBodyData[i].mfMass = mvBodies[i]->GetMass();
	}

	///////////////////////
	// Effects stuff
	SetupEffectData();
	
	///////////////////////
	// Setup implemented 
	OnSetupAfterLoad(apWorld);

	OhplA5Freeze(this);
}

//-----------------------------------------------------------------------

void iLuxProp::SetParentBone(cBoneState * apParentBone, const cMatrixf & apParentBoneOffsetMatrix, tString asParentName, tString asParentBoneName)
{
    mpParentBone = apParentBone;
    ParentBoneOffsetMatrix() = apParentBoneOffsetMatrix;

	Str(kOhplA5eStr_ParentEntityName) = asParentName;
	Str(kOhplA5eStr_ParentBoneName) = asParentBoneName;

    if ( mvBodies.size() > 0 )
    {
        iPhysicsBody *pBody = mvBodies[0];

        S().body_mass_backup = pBody->GetMass();
        S().body_collide_backup = pBody->GetCollide();
        S().body_collide_character_backup = pBody->GetCollideCharacter();
        S().body_active_backup = pBody->IsActive();
        BodyMatrixBackup() = pBody->GetLocalMatrix();

		pBody->SetMass(0);
		pBody->SetCollide(false);
		pBody->SetCollideCharacter(false);
		pBody->SetActive(false);
		pBody->SetMatrix(cMath::MatrixMul(mpParentBone->GetWorldMatrix(),ParentBoneOffsetMatrix()));
    }
}

//-----------------------------------------------------------------------

void iLuxProp::DetachFromParentBone()
{
    if ( mpParentBone != NULL && mvBodies.size() > 0 )
    {
        mpParentBone = NULL;

        iPhysicsBody *pBody = mvBodies[0];
        pBody->SetMass(S().body_mass_backup);
		pBody->SetCollide(S().body_collide_backup);
		pBody->SetCollideCharacter(S().body_collide_character_backup);
		pBody->SetActive(S().body_active_backup);
		//pBody->SetMatrix(BodyMatrixBackup());
    }

	Str(kOhplA5eStr_ParentBoneName) = "";
	Str(kOhplA5eStr_ParentEntityName) = "";
}

//-----------------------------------------------------------------------

void iLuxProp::UpdateParentBone(float afTimeStep)
{
    if ( mpParentBone && mvBodies.size() > 0)
	{
        //this->GetMeshEntity()->SetWorldMatrix(cMath::MatrixMul(mpParentBone->GetWorldMatrix(),ParentBoneOffsetMatrix()));
        iPhysicsBody *pBody = mvBodies[0];

		pBody->SetMatrix(cMath::MatrixMul(mpParentBone->GetWorldMatrix(),ParentBoneOffsetMatrix()));
	}
}

//-----------------------------------------------------------------------


void iLuxProp::OnUpdate(float afTimeStep)
{
	UpdateParentBone(afTimeStep);

	///////////////////////
	// Prop update
	UpdateMoving(afTimeStep);
	UpdateCheckIfOutsidePlayer(afTimeStep);
	UpdateEffectFading(afTimeStep);
	UpdateMeshFading(afTimeStep);
	UpdateAnimation(afTimeStep);
	UpdateAttachedProps(afTimeStep, false);

	///////////////////////
	// Connections
	for(size_t i=0; i<mvInteractConnections.size(); ++i)
	{
		mvInteractConnections[i]->Update(afTimeStep);
		mvInteractConnections[i]->UpdateProp(afTimeStep);
	}

	//////////////////////
	// Specific update
	UpdatePropSpecific(afTimeStep);

	OhplA5PropDump(this);

	//if(mvLights.size() > 0)
	//	Log("End Color: %s\n", mvLights[0]->GetDiffuseColor().ToString().c_str());
}

//-----------------------------------------------------------------------

void iLuxProp::BeforeEntityDestruction()
{
	if(S().dissolve_on_destruction && mpMeshEntity)
	{
		GetMap()->AddDissolveEntity(mpMeshEntity, S().dissolve_time);
	}

	BeforePropDestruction();
}

//-----------------------------------------------------------------------

void iLuxProp::OnRenderSolid(cRendererCallbackFunctions* apFunctions)
{
	return;
	if(mvBodies.size()<=0) return;
	
	cBoundingVolume* pBV = mvBodies[0]->GetBoundingVolume();
	apFunctions->GetLowLevelGfx()->DrawBoxMinMax(pBV->GetMin(), pBV->GetMax(),cColor(1,1,1,1));
}

//-----------------------------------------------------------------------

OhplGa4EffectsIn iLuxProp::Ga4EffectsEnv(bool abActive, bool abFade)
{
	OhplGa4EffectsIn env;
	ohpl_a5e_effects_env(mhState, abActive, abFade, (int)mvParticleSystems.size(), (int)mvSoundEntities.size(), &env);
	return env;
}

void iLuxProp::SetEffectsActive(bool abActive, bool abFadeAndPlaySounds)
{
	OhplGa4Run run(this);
	ohpl_a5e_effects_set_active(mhState, abActive, abFadeAndPlaySounds, (int)mvParticleSystems.size(), (int)mvSoundEntities.size(), Ga4Lights(), Ga4LightNum(), run.Sink());
	run.Finish();
}

//-----------------------------------------------------------------------

void iLuxProp::GiveDamage(float afAmount, int alStrength)
{
	float fAmount;
	float fHealth = ohpl_a5e_give_damage(mhState, afAmount, alStrength, &fAmount);

	SetHealth(fHealth);

	OnDamage(fAmount, alStrength);
}

//-----------------------------------------------------------------------

void iLuxProp::SetDisableCollisionUntilOutSidePlayer(bool abX)
{
	Base().check_outside_player = abX;

	if(Base().check_outside_player)
	{
		for(size_t i=0; i<mvBodies.size(); ++i)
		{
			iPhysicsBody *pBody = mvBodies[i];
			pBody->SetCollideCharacter(false);
		}
	}
}

//-------------------------------------------------------------------

void iLuxProp::MoveLinearTo(const cVector3f& avGoal, float afAcc, float afMaxSpeed, float afSlowdownDist, bool abResetSpeed)
{
	OhplGa4Run run(this);
	ohpl_ga4_move_linear_to(&Base(), avGoal.v, afAcc, afMaxSpeed, afSlowdownDist, abResetSpeed, run.Sink());
	run.Finish();
}

//-------------------------------------------------------------------

void iLuxProp::MoveAngularTo(const cMatrixf& a_mtxGoal, float afAcc, float afMaxSpeed, float afSlowdownDist, bool abResetSpeed,
							 bool abUseOffset, const cVector3f &avWorldOffset, const cVector3f &avLocalOffset)
{
	OhplGa4Run run(this);
	ohpl_ga4_move_angular_to(&Base(), a_mtxGoal.v, afAcc, afMaxSpeed, afSlowdownDist, abResetSpeed, abUseOffset, avWorldOffset.v, avLocalOffset.v, run.Sink());
	run.Finish();
}

//-------------------------------------------------------------------

void iLuxProp::RotateAtSpeed(	float afAcc, float afGoalSpeed, const cVector3f& avAxis, bool abResetSpeed,
								 bool abUseOffset, const cVector3f &avWorldOffset, const cVector3f &avLocalOffset)
{
	OhplGa4Run run(this);
	ohpl_ga4_rotate_at_speed(&Base(), afAcc, afGoalSpeed, avAxis.v, abResetSpeed, abUseOffset, avWorldOffset.v, avLocalOffset.v, run.Sink());
	run.Finish();
}

//-------------------------------------------------------------------

void iLuxProp::StopMove()
{
	OhplGa4Run run(this);
	ohpl_ga4_stop_move(&Base(), run.Sink());
	run.Finish();
}

//-------------------------------------------------------------------

void iLuxProp::FadeInMeshEntity(float afTime)
{
	OhplGa4Run run(this);
	ohpl_ga4_fade_in_mesh(&Base(), afTime, mpMeshEntity!=NULL, run.Sink());
	run.Finish();
}

//-------------------------------------------------------------------

void iLuxProp::ResetProperties()
{
	///////////////////////////////////
	// Reset bodies
    for(size_t i=0; i<mvBodies.size(); ++i)
	{
		cMatrixf mtxBody = cMath::MatrixMul(OnLoadTransformRef(), mvBodyExtraData[i].m_mtxLocalTransform);
        iPhysicsBody *pBody = mvBodies[i];

		pBody->SetMatrix(mtxBody);
		pBody->SetLinearVelocity(0);
		pBody->SetAngularVelocity(0);
	}
	
	///////////////////////////////////
	// Reset variables
	ohpl_ga4_reset_move(&Base());
	mpMoveLoopSound = NULL;

	S().health = 100;

	///////////////////////////////////
	// Reset type specific
	OnResetProperties();
}

//-------------------------------------------------------------------

void iLuxProp::PlayAnimation(const tString& asName, float afFadeTime, bool abLoop, const tString& asCallback)
{
	if(mpMeshEntity==NULL) return;

	int lIdx = mpMeshEntity->GetAnimationStateIndex(asName);
	if(lIdx<0)
	{
		Error("Could not find animation '%s' for entity '%s'\n", asName.c_str(), GetName().c_str());
		return;
	}

	mpMeshEntity->PlayFadeTo(lIdx, abLoop, afFadeTime);
	if(abLoop==false)	S().anim_index = lIdx;
	else				S().anim_index = -1;
	
	if(abLoop==false)	Str(kOhplA5eStr_AnimCallback) = asCallback;
	else				Str(kOhplA5eStr_AnimCallback) = "";
}

//-------------------------------------------------------------------

void iLuxProp::StopAnimation()
{
	if(mpMeshEntity==NULL) return;

	mpMeshEntity->Stop();
}

//-------------------------------------------------------------------

void iLuxProp::PlayCurrentAnimation(float afFadeTime, bool abLoop)
{
	if(mpMeshEntity==NULL) return;

	for(int i = 0; i < mpMeshEntity->GetAnimationStateNum(); ++i)
	{
		cAnimationState *pState = mpMeshEntity->GetAnimationState(i);
		if(pState && pState->IsActive())
		{
			pState->SetLoop(abLoop);
			pState->SetSpeed(pState->GetBaseSpeed());
		}
	}
}
	
void iLuxProp::PauseCurrentAnimation(float afFadeTime)
{
	if(mpMeshEntity==NULL) return;

	for(int i = 0; i < mpMeshEntity->GetAnimationStateNum(); ++i)
	{
		cAnimationState *pState = mpMeshEntity->GetAnimationState(i);
		if(pState && pState->IsActive()) pState->SetSpeed(0);
	}
}

//-------------------------------------------------------------------

void iLuxProp::SetAnimationSpeed(float afSpeed)
{
	if(mpMeshEntity==NULL) return;

	//////////////
	// Set the animation speed of all states
	for(int i = 0; i < mpMeshEntity->GetAnimationStateNum(); ++i)
	{
		cAnimationState *pState = mpMeshEntity->GetAnimationState(i);

		if(pState)
		{
			////////////
			// Set the speed
			pState->SetSpeed(afSpeed);
		}
	}
}

void iLuxProp::SetAnimationPosition(float afPosition)
{
	if(mpMeshEntity==NULL) return;

	//////////////
	// Set the animation speed of all states
	for(int i = 0; i < mpMeshEntity->GetAnimationStateNum(); ++i)
	{
		cAnimationState *pState = mpMeshEntity->GetAnimationState(i);

		if(pState->IsActive())
		{
			////////////
			// Set the speed
			pState->SetTimePosition(afPosition);
		}
	}
}

//-------------------------------------------------------------------

void iLuxProp::SetHealth(float afX)
{
	S().health = afX;

	OnHealthChange();
}

//-------------------------------------------------------------------

iEntity3D* iLuxProp::GetAttachEntity()
{
	if(mvBodies.empty())
	{
		return mpMeshEntity;
	}
	else
	{
		return mpMainBody ? mpMainBody : mvBodies[0];
	}
}

//-------------------------------------------------------------------

void iLuxProp::SetStaticPhysics(bool abX)
{
	if(S().static_physics == abX) return;

	S().static_physics = abX;

    for(size_t i=0; i<mvBodies.size(); ++i)
	{
		iPhysicsBody *pBody = mvBodies[i];

		pBody->SetMass(S().static_physics ? 0 : mvBodyData[i].mfMass);
		pBody->SetLinearVelocity(0);
		pBody->SetAngularVelocity(0);
	}
}

//-------------------------------------------------------------------

void iLuxProp::AddAndAttachProp(const tString& asName, const tString& asFileName, const cMatrixf& a_mtxOffset)
{
	if(GetMainBody()==NULL)
	{
		Error("Could not attach prop %s to %s because it does not have a main body!\n", GetName().c_str(), asFileName.c_str());
		return;
	}

	/////////////////////////////////
	// Create the entity
	GetMap()->ResetLatestEntity();
	GetMap()->CreateEntity(asName, asFileName, cMatrixf::Identity,1);
    
	iLuxEntity *pEntity = GetMap()->GetLatestEntity();
	if(pEntity==NULL || pEntity->GetEntityType() != eLuxEntityType_Prop || pEntity->GetName() != asName)
	{
		Error("Could not create attach entity '%s' for prop '%s'\n", asFileName.c_str(), GetName().c_str());
		return;
	}

	iLuxProp* pProp =  static_cast<iLuxProp*>(pEntity);

	/////////////////////////////////
	// This prop shall not be saved!
	pProp->SetIsSaved(false);

	/////////////////////////////////
	// Turn off collision on all bodies and set mass to 0
	for(size_t i=0; i<pProp->mvBodies.size(); ++i)
	{
		iPhysicsBody *pBody = pProp->mvBodies[i];
		pBody->SetMass(0);
		pBody->SetCollide(false);
		pBody->SetCollideCharacter(false);
		pBody->SetActive(false);
	}
	
	/////////////////////////////////
	// Create attachment data
	cLuxProp_AttachedProp *pAttachProp = hplNew(cLuxProp_AttachedProp, ());
	pAttachProp->msName = asName;
	pAttachProp->msFileName = asFileName;
	pAttachProp->m_mtxOffset = a_mtxOffset;
	pAttachProp->mpProp = pProp;

	mlstAttachedProps.push_back(pAttachProp);
	pProp->SetAttachmentParent(this);

	//////////////////////////////////
	// Update the attached prop matrix so it starts out properly!
	UpdateAttachedProps(0, true);
}

//-------------------------------------------------------------------

bool iLuxProp::DestroyAttachedProp(const tString& asName)
{
	tLuxProp_AttachedPropListIt it = mlstAttachedProps.begin(); 
	for(; it != mlstAttachedProps.end(); ++it)
	{
		cLuxProp_AttachedProp *pAttachedProp = *it;
        if(pAttachedProp->msName == asName)
		{
			DestroyAttachedProp(pAttachedProp);
			mlstAttachedProps.erase(it);
			return true;
		}
	}

	return false;
}

//-------------------------------------------------------------------

void iLuxProp::DestroyAttachedProp(cLuxProp_AttachedProp *apAttachedProp)
{
	apAttachedProp->mpProp->mpAttachmentParent = NULL; //Must set this null, else it will try and erase itself when delted!
    GetMap()->DestroyEntity(apAttachedProp->mpProp);
	hplDelete(apAttachedProp);
}

//-------------------------------------------------------------------

bool iLuxProp::RemoveAttachedProp(iLuxProp *apProp)
{
	tLuxProp_AttachedPropListIt it = mlstAttachedProps.begin(); 
	for(; it != mlstAttachedProps.end(); ++it)
	{
		cLuxProp_AttachedProp *pAttachedProp = *it;
		if(pAttachedProp->mpProp == apProp)
		{
			apProp->SetAttachmentParent(NULL);
			hplDelete(pAttachedProp);

			mlstAttachedProps.erase(it);
			return true;
		}
	}
	return false;
}

//-------------------------------------------------------------------

int iLuxProp::AddInteractConnection(iLuxInteractConnection *apConnection)
{
	mvInteractConnections.push_back(apConnection);
	return (int) mvInteractConnections.size()-1;
}

iLuxInteractConnection* iLuxProp::GetInteractionConnectionFromIndex(int alIndex)
{
	return mvInteractConnections[alIndex];
}

iLuxInteractConnection* iLuxProp::GetInteractionConnectionFromName(const tString& asName)
{
	return (iLuxInteractConnection*)STLFindByName(mvInteractConnections, asName);
}

void iLuxProp::DestroyInteractConnection(iLuxInteractConnection *apConnection)
{
	STLFindAndDelete(mvInteractConnections, apConnection);
}

//-----------------------------------------------------------------------

void iLuxProp::InteractConnectionLimit(int alState)
{
	for(size_t i=0; i<mvInteractConnections.size(); ++i)
	{
		iLuxInteractConnection *pConnection = mvInteractConnections[i];
        
		if(pConnection->GetInteractionOnly() && S().interacted_with==false) continue;

		mvInteractConnections[i]->OnLimit(alState);	
	}
}

void iLuxProp::InteractConnectionTurn(float afAngle, float afPrevAngle, float afMinAngle, float afMaxAngle)
{
	//if(abs(afAngle - afPrevAngle) < 0.001f) return;

	float fT = ohpl_ga4_connection_turn(afAngle, afMinAngle, afMaxAngle);

	for(size_t i=0; i<mvInteractConnections.size(); ++i)
	{
		iLuxInteractConnection *pConnection = mvInteractConnections[i];

		if(pConnection->GetInteractionOnly() && S().interacted_with==false) continue;

		pConnection->OnTurn(afAngle - afPrevAngle, fT);
	}
}

//-----------------------------------------------------------------------

iPhysicsBody* iLuxProp::GetBodyFromID(int alID)
{
	for(size_t i=0; i<mvBodies.size(); ++i)
	{
		iPhysicsBody *pBody = mvBodies[i];
		if(pBody->GetUniqueID() == alID) return pBody;
	}

	return NULL;
}

//-----------------------------------------------------------------------

int iLuxProp::GetBodyIndexFromName(const tString& asName)
{
	tString sFinalName = GetName() + '_'+asName;
	for(size_t i=0; i<mvBodies.size(); ++i)
	{
		iPhysicsBody *pBody = mvBodies[i];
		if(pBody->GetName() == sFinalName) return (int)i;
	}
	return -1;
}

//-----------------------------------------------------------------------


//////////////////////////////////////////////////////////////////////////
// PRIVATE METHODS
//////////////////////////////////////////////////////////////////////////

//-----------------------------------------------------------------------

void iLuxProp::OnSetActive(bool abX)
{	
	///////////////
	//Bodies
	for(size_t i=0; i<mvBodies.size(); ++i)
	{
		mvBodies[i]->SetActive(abX);
	}

	///////////////////
	//Mesh entity
	if(mpMeshEntity && S().show_mesh)
	{
		mpMeshEntity->SetActive(abX);
		mpMeshEntity->SetVisible(abX);
	}

	///////////////////
	//Lights
	for(size_t i=0; i<mvLights.size(); ++i)
	{
		mvLights[i]->SetVisible(abX);
		mvLights[i]->SetActive(abX);
	}

	///////////////////
	//Particle systems
	for(size_t i=0; i<mvParticleSystems.size(); ++i) 
	{
		cParticleSystem *pPS = mvParticleSystems[i];
		if(pPS)
		{
			pPS->SetVisible(abX);
			pPS->SetActive(abX);
		}
	}

	///////////////////
	//Billboards
	for(size_t i=0; i<mvBillboards.size(); ++i)
	{
		mvBillboards[i]->SetActive(abX);
		mvBillboards[i]->SetVisible(abX);
	}

	///////////////////
	//Beams
	for(size_t i=0; i<mvBeams.size(); ++i)
	{
		mvBeams[i]->SetActive(abX);
		mvBeams[i]->SetVisible(abX);
	}

	///////////////////
	//Sound entities
	for(size_t i=0; i<mvSoundEntities.size(); ++i) 
	{
		cSoundEntity *pSoundEntity = mvSoundEntities[i];

		if(abX)	pSoundEntity->Play(false);
		else	pSoundEntity->Stop(false);	
	}
	
	ImplementedOnSetActive(abX);
}



//-----------------------------------------------------------------------

void iLuxProp::SetupEffectData()
{
	/////////////////////
	// Get particle data
	for(size_t i=0; i<mvParticleSystems.size(); ++i)
	{
		cParticleSystem *pPS = mvParticleSystems[i];
		cLuxProp_PSData psData;

		psData.msName = pPS->GetName().c_str();
		psData.msDataName = pPS->GetDataName();
		psData.m_mtxLocalTransform = pPS->GetLocalMatrix();
		psData.mpParent = pPS->GetEntityParent();

		mvEffectPSData.push_back(psData);
	}

	/////////////////////
	// Get light data
	for(size_t i=0; i<mvLights.size(); ++i)
	{
		iLight *pLight = mvLights[i];
		cLuxProp_LightData lightData;

		lightData.mOnColor = pLight->GetDiffuseColor();
		lightData.mfOnRadius = pLight->GetRadius();
		lightData.mbFlickering = pLight->GetFlickerActive();

		//TODO: Check all lights?
		if(i==0 && pLight->GetFlickerActive()) S().has_flickering = true;

		mvEffectLightData.push_back(lightData);
	}

	/////////////////////
	// Get billboard data
	for(size_t i=0; i<mvBillboards.size(); ++i)
	{
		cBillboard *pBillboard = mvBillboards[i];
		cLuxProp_BillboardData bbData;

		bbData.mbConnectedToLight = BillboardConnectedToLight(pBillboard);
		bbData.mOnColor = pBillboard->GetColor();

		mvEffectBillboardData.push_back(bbData);	
	}
}

//-----------------------------------------------------------------------

bool iLuxProp::BillboardConnectedToLight(cBillboard *apBB)
{
	for(size_t light=0; light<mvLights.size(); ++light)
	{
		iLight *pLight = mvLights[light];
		if(pLight->HasBillboard(apBB)) return true;
	}
	return false;
}

//-----------------------------------------------------------------------

void iLuxProp::UpdateEffectFading(float afTimeStep)
{
	OhplGa4Run run(this);
	ohpl_a5e_effects_update(mhState, afTimeStep, Ga4Lights(), Ga4LightNum(), mpMeshEntity!=NULL, run.Sink());
	run.Finish();
}


//-----------------------------------------------------------------------

void iLuxProp::UpdateMeshFading(float afTimeStep)
{
	OhplGa4Run run(this);
	ohpl_ga4_mesh_fading(&Base(), afTimeStep, mpMeshEntity!=NULL, run.Sink());
	run.Finish();
}

//-----------------------------------------------------------------------

void iLuxProp::UpdateAttachedProps(float afTimeStep, bool abForceUpdate)
{
	if(mlstAttachedProps.empty()) return;
	if(abForceUpdate==false && GetMainBody()->GetEnabled()==false) return;

	tLuxProp_AttachedPropListIt it = mlstAttachedProps.begin(); 
	for(; it != mlstAttachedProps.end(); ++it)
	{
		cLuxProp_AttachedProp *pAttachProp = *it;
		iLuxProp *pProp = pAttachProp->mpProp;
		if(pProp->GetBodyNum()<=0) continue;

		iPhysicsBody *pBody = pProp->GetBody(0);
		
		cMatrixf mtxProp = cMath::MatrixMul(GetMainBody()->GetLocalMatrix(), 
											cMath::MatrixMul(pAttachProp->m_mtxOffset, pProp->mvBodyExtraData[0].m_mtxLocalTransform));
		pBody->SetMatrix(mtxProp);
	}
}

//-----------------------------------------------------------------------

void iLuxProp::UpdateAnimation(float afTimeStep)
{
	bool bOver = false;
	if(S().anim_index>=0)
	{
		cAnimationState *pAnimState = mpMeshEntity->GetAnimationState(S().anim_index);
		bOver = pAnimState->IsOver();
	}

	OhplGa4Run run(this);
	ohpl_a5e_anim_update(mhState, bOver, run.Sink());
	run.Finish();
}

//-----------------------------------------------------------------------

void iLuxProp::UpdateMoveSoundVolume()
{
	if(mpMoveLoopSound==NULL) return;

	cSoundEntry *pEntry = mpMoveLoopSound->GetSoundEntry(eSoundEntityType_Main, true);
	if(pEntry) pEntry->SetVolumeMul(Base().moving_volume);
}

//-----------------------------------------------------------------------

void iLuxProp::UpdateMoving(float afTimeStep)
{
	bool bLoopAlive = mpMoveLoopSound && GetMap()->GetWorld()->SoundEntityExists(mpMoveLoopSound, S().move_loop_sound_id);

	OhplGa4Run run(this);
	ohpl_a5e_update_moving(mhState, afTimeStep, Base().moving ? GetMainBody()->GetLocalMatrix().v : NULL, mpMoveLoopSound != NULL, bLoopAlive, run.Host(), run.Sink());
	run.Finish();
}

//-----------------------------------------------------------------------

void iLuxProp::UpdateCheckIfOutsidePlayer(float afTimeStep)
{
	if(Base().check_outside_player==false) return;

	iPhysicsBody *pPlayerBody = gpBase->mpPlayer->GetCharacterBody()->GetCurrentBody();

	std::vector<OhplGa4OutsideBody> vBodies(mvBodies.size());
	for(size_t i=0; i<mvBodies.size(); ++i)
	{
		iPhysicsBody *pBody = mvBodies[i];
		OhplGa4OutsideBody &b = vBodies[i];

		b.collide_character = pBody->GetCollideCharacter();
		b.default_collide_character = mvDefaultBodySettings[i].mbCollideCharacter;
		cVector3f vPos = pBody->GetLocalPosition();
		cVector3f vVel = pBody->GetLinearVelocity();
		memcpy(b.pos, vPos.v, sizeof(b.pos));
		memcpy(b.vel, vVel.v, sizeof(b.vel));
	}
	cVector3f vPlayerPos = pPlayerBody->GetLocalPosition();

	OhplGa4Run run(this);
	bool bDone = ohpl_ga4_outside_player(vBodies.empty() ? NULL : &vBodies[0], (int)vBodies.size(), vPlayerPos.v, run.Host(), run.Sink());
	run.Finish();

	if(bDone)
	{
		Base().check_outside_player = false;
	}
}

//-----------------------------------------------------------------------

void iLuxProp::Ga4MovePush(const float *apAdd, float *apOut)
{
	iPhysicsWorld *pPhysicsWorld = GetMap()->GetPhysicsWorld();
	iPhysicsBody *pBody = GetMainBody();

	cMatrixf mtxNew = pBody->GetLocalMatrix();
	cVector3f vAdd(apAdd[0], apAdd[1], apAdd[2]);
	mtxNew.SetTranslation(mtxNew.GetTranslation() + vAdd);

	cVector3f vPushVec(0);
	pPhysicsWorld->CheckShapeWorldCollision(&vPushVec,pBody->GetShape(),mtxNew, NULL, true, false);
	apOut[0] = vPushVec.x; apOut[1] = vPushVec.y; apOut[2] = vPushVec.z;
}

//-----------------------------------------------------------------------

bool iLuxProp::Ga4OutsideCollides(int alIdx)
{
	iPhysicsWorld *pPhysicsWorld = mpWorld->GetPhysicsWorld();
	iPhysicsBody *pPlayerBody = gpBase->mpPlayer->GetCharacterBody()->GetCurrentBody();
	iPhysicsBody *pBody = mvBodies[alIdx];

	cCollideData collideData;
	collideData.SetMaxSize(1);

	return pPhysicsWorld->CheckShapeCollision(	pBody->GetShape(),pBody->GetLocalMatrix(),
												pPlayerBody->GetShape(), pPlayerBody->GetLocalMatrix(),
												collideData,1,false);
}

//-----------------------------------------------------------------------

void iLuxProp::Ga4ApplyOp(const OhplGa4Op &aOp)
{
	switch(aOp.code)
	{
	case kOhplGa4Op_FxPsCreateAll:
		for(size_t i=0; i<mvParticleSystems.size(); ++i)
		{
			cLuxProp_PSData *pPSData = &mvEffectPSData[i];
			cParticleSystem *pPS = mpWorld->CreateParticleSystem(pPSData->msName, pPSData->msDataName,1);
			if(pPS)
			{
				pPS->SetMatrix(pPSData->m_mtxLocalTransform);
				if(pPSData->mpParent) pPSData->mpParent->AddChild(pPS);
			}

			mvParticleSystems[i] = pPS;
		}
		break;
	case kOhplGa4Op_FxLightFadeOn:
		mvLights[aOp.i]->FadeTo(mvEffectLightData[aOp.i].mOnColor, mvEffectLightData[aOp.i].mfOnRadius, aOp.f[0]);
		break;
	case kOhplGa4Op_FxLightSetOn:
		mvLights[aOp.i]->SetDiffuseColor(mvEffectLightData[aOp.i].mOnColor);
		mvLights[aOp.i]->SetRadius(mvEffectLightData[aOp.i].mfOnRadius);
		mvLights[aOp.i]->SetFlickerActive(mvEffectLightData[aOp.i].mbFlickering);
		break;
	case kOhplGa4Op_FxSoundFadeIn:
		mvSoundEntities[aOp.i]->FadeIn(aOp.f[0]);
		break;
	case kOhplGa4Op_FxSoundPlay:
		mvSoundEntities[aOp.i]->Play(false);
		break;
	case kOhplGa4Op_FxPsKillAll:
		for(size_t i=0; i<mvParticleSystems.size(); ++i)
		{
			cParticleSystem *pPS = mvParticleSystems[i];
			mvParticleSystems[i] = NULL;

			if(aOp.j)	pPS->Kill();
			else		mpWorld->DestroyParticleSystem(pPS);
		}
		break;
	case kOhplGa4Op_FxLightOff:
		{
			iLight *pLight = mvLights[aOp.i];
			pLight->StopFading();
			pLight->SetFlickerActive(false);
			if(aOp.j)
			{
				pLight->FadeTo(EffectsOffLightColor(), aOp.f[0], aOp.f[1]);
			}
			else
			{
				pLight->SetDiffuseColor(EffectsOffLightColor());
				pLight->SetRadius(aOp.f[0]);
			}
		}
		break;
	case kOhplGa4Op_FxSoundFadeOut:
		mvSoundEntities[aOp.i]->FadeOut(aOp.f[0]);
		break;
	case kOhplGa4Op_FxSoundStop:
		mvSoundEntities[aOp.i]->Stop(false);
		break;
	case kOhplGa4Op_FxChangeSound:
		{
			tString sSound = aOp.i ? Str(kOhplA5eStr_EffectsOnSound) : Str(kOhplA5eStr_EffectsOffSound);

			if(sSound != "")
			{
				cSoundEntity *pSound = mpWorld->CreateSoundEntity(GetName() + "_lightlitchange",sSound, true);
				if(pSound)
				{
					pSound->SetPosition(GetWorldCenterPos());
				}
			}
		}
		break;
	case kOhplGa4Op_FxLightFlicker:
		mvLights[aOp.i]->SetFlickerActive(mvEffectLightData[aOp.i].mbFlickering);
		break;
	case kOhplGa4Op_FxBillboards:
		for(size_t i=0; i<mvBillboards.size(); ++i)
		{
			cBillboard *pBillboard = mvBillboards[i];
			if(mvEffectBillboardData[i].mbConnectedToLight) continue;

			pBillboard->SetColor(mvEffectBillboardData[i].mOnColor * aOp.f[0]);
		}
		break;
	case kOhplGa4Op_FxMeshIllum:
		mpMeshEntity->SetIlluminationAmount(aOp.f[0]);
		break;
	case kOhplGa4Op_Coverage:
		mpMeshEntity->SetCoverageAmount(aOp.f[0]);
		break;
	case kOhplGa4Op_SndMoveStart:
		PlaySound("MoveStart", Str(kOhplA5eStr_MoveStartSound),true, true);
		break;
	case kOhplGa4Op_SndMoveStop:
		PlaySound("MoveStop", Str(kOhplA5eStr_MoveStopSound),true, true);
		break;
	case kOhplGa4Op_MoveLoopStart:
		mpMoveLoopSound = PlaySound("MoveLoop",Str(kOhplA5eStr_MoveLoopSound),false, true);
		if(mpMoveLoopSound)
		{
			S().move_loop_sound_id = mpMoveLoopSound->GetCreationID();
			mpMoveLoopSound->Play(false);

			cSoundEntry* pEntry = mpMoveLoopSound->GetSoundEntry(eSoundEntityType_Main, true);
			if(pEntry) pEntry->SetVolumeMul(0);
		}
		break;
	case kOhplGa4Op_MoveLoopVolume:
		UpdateMoveSoundVolume();
		break;
	case kOhplGa4Op_MoveLoopKill:
		mpMoveLoopSound->Stop(false);
		GetMap()->GetWorld()->DestroySoundEntity(mpMoveLoopSound);

		mpMoveLoopSound = NULL;
		if(aOp.j) S().move_loop_sound_id = -1;
		break;
	case kOhplGa4Op_StaticLinearMove:
		GetMainBody()->StaticLinearMove(cVector3f(aOp.v[0], aOp.v[1], aOp.v[2]));
		break;
	case kOhplGa4Op_StaticAngularMove:
		GetMainBody()->StaticAngularMove(cVector3f(aOp.v[0], aOp.v[1], aOp.v[2]));
		break;
	case kOhplGa4Op_OnStartMove:
		OnStartMove();
		break;
	case kOhplGa4Op_OutsideImpulse:
		mvBodies[aOp.i]->AddImpulse(cVector3f(aOp.v[0], aOp.v[1], aOp.v[2]));
		break;
	case kOhplGa4Op_OutsideCollideChar:
		mvBodies[aOp.i]->SetCollideCharacter(true);
		break;
	case kOhplGa4Op_ConnLimit:
		InteractConnectionLimit(aOp.i);
		break;
	case kOhplGa4Op_ConnTurn:
		InteractConnectionTurn(aOp.f[0], aOp.f[1], aOp.f[2], aOp.f[3]);
		break;
	case kOhplGa4Op_ConnState:
		ConnectionStateChange(aOp.i);
		break;
	case kOhplGa4Op_RunAnimCallback:
		GetMap()->RunScript(Str(kOhplA5eStr_AnimCallback) + "(\""+ GetName() + "\")");
		break;
	}
}

//-----------------------------------------------------------------------

cVector3f iLuxProp::GetWorldCenterPos()
{
	cVector3f vCenterPos = 0;
	if(mvBodies.empty()==false)
	{
		iPhysicsBody *pBody = mpMainBody ? mpMainBody : mvBodies[0];
		vCenterPos = pBody->GetWorldPosition();
	}
	else
	{
		vCenterPos = mpMeshEntity->GetBoundingVolume()->GetWorldCenter();
	}
	return vCenterPos;
}

//-----------------------------------------------------------------------

//////////////////////////////////////////////////////////////////////////
// SAVE DATA STUFF
//////////////////////////////////////////////////////////////////////////

//-----------------------------------------------------------------------

kSerializeRustClass(cLuxPropConnectedProp)


//-----------------------------------------------------------------------

kSerializeRustClassV(iLuxProp_SaveData, iLuxEntity_SaveData)

//-----------------------------------------------------------------------

iLuxProp_SaveData::~iLuxProp_SaveData()
{
	for(size_t i=0; i<mvInteractConnections.Size(); ++i)
	{
		iLuxInteractConnection_SaveData *pSaveConn = mvInteractConnections[i];
		hplDelete(pSaveConn);
	}
}

//-----------------------------------------------------------------------

cEnginePS_SaveData* iLuxProp_SaveData::GetParticleSystem(cParticleSystem* apPS)
{
	if(apPS==NULL) return NULL;

	for(size_t i=0; i<mvPS.Size();++i)
		if(mvPS[i].msName == apPS->GetName()) return &mvPS[i];

	return NULL;
}
cEngineSound_SaveData* iLuxProp_SaveData::GetSoundEntity(cSoundEntity* apSound)
{
	for(size_t i=0; i<mvSounds.Size();++i)
		if(mvSounds[i].msName == apSound->GetName()) return &mvSounds[i];

	return NULL;
}
cEngineJoint_SaveData* iLuxProp_SaveData::GetJoint(iPhysicsJoint* apJoint)
{
	for(size_t i=0; i<mvJoints.Size();++i)
		if(mvJoints[i].msName == apJoint->GetName()) return &mvJoints[i];

	return NULL;
}

//-----------------------------------------------------------------------

iLuxEntity* iLuxProp_SaveData::CreateEntity(cLuxMap *apMap)
{
	cWorld *pWorld = apMap->GetWorld();
	apMap->ResetLatestEntity();
	pWorld->CreateEntity(msName,m_mtxOnLoadTransform, msFileName, mlID, true, mvOnLoadScale);

	return apMap->GetLatestEntity();
}

//-----------------------------------------------------------------------

void iLuxProp::SaveToSaveData(iLuxEntity_SaveData* apSaveData)
{
	///////////////////////
	// Init
	super_class::SaveToSaveData(apSaveData);
	iLuxProp_SaveData *pData = static_cast<iLuxProp_SaveData*>(apSaveData);

    cWorld *pWorld = mpWorld;
	iPhysicsWorld *pPhysicsWorld = pWorld->GetPhysicsWorld();

	///////////////////////
	//Properties
	pData->msFileName = Str(kOhplA5eStr_FileName);
	pData->m_mtxOnLoadTransform = OnLoadTransformRef();
	pData->mvOnLoadScale = OnLoadScaleRef();

	pData->mfHealth = S().health;

	pData->mbCheckOutsidePlayer = Base().check_outside_player;

	pData->mbEffectsActive = Base().effects_active;
	pData->mfEffectsAlpha = Base().effects_alpha;

	pData->mbStaticPhysics = S().static_physics;

	pData->mbMoving = Base().moving;

	pData->mbMovingLinear = Base().moving_linear;
	pData->mfMoveLinearMaxSpeed = Base().linear.max_speed;
	pData->mfMoveLinearAcc = Base().linear.acc;
	pData->mfMoveLinearSpeed = Base().linear.speed;
	pData->mfMoveLinearSlowdownDist = Base().linear.slowdown;
	pData->mvMoveLinearGoal = cVector3f(Base().linear.goal[0], Base().linear.goal[1], Base().linear.goal[2]);

	pData->mbMovingAngular = Base().moving_angular;
	pData->mfMoveAngularMaxSpeed = Base().angular.max_speed;
	pData->mfMoveAngularAcc = Base().angular.acc;
	pData->mfMoveAngularSpeed = Base().angular.speed;
	pData->mfMoveAngularSlowdownDist = Base().angular.slowdown;
	memcpy(pData->m_mtxMoveAngularGoal.v, Base().angular.goal, sizeof(Base().angular.goal));

	
	pData->mbMoveAngularNoGoal = Base().angular.no_goal;
	pData->mvMoveAngularNoGoalDir = cVector3f(Base().angular.no_goal_dir[0], Base().angular.no_goal_dir[1], Base().angular.no_goal_dir[2]);

	pData->mbMoveAngularUseOffset = Base().angular.use_offset;
	pData->mvMoveAngularWorldOffset = cVector3f(Base().angular.world_offset[0], Base().angular.world_offset[1], Base().angular.world_offset[2]);
	pData->mvMoveAngularLocalOffset = cVector3f(Base().angular.local_offset[0], Base().angular.local_offset[1], Base().angular.local_offset[2]);

	pData->mlCurrentNonLoopAnimIndex = S().anim_index;
	pData->msAnimCallback = Str(kOhplA5eStr_AnimCallback);

    pData->mpParentBoneOffsetMatrix = ParentBoneOffsetMatrix();
    pData->msParentEntityName = Str(kOhplA5eStr_ParentEntityName);
	pData->msParentBoneName = Str(kOhplA5eStr_ParentBoneName);

	pData->mfBodyMassBackup = S().body_mass_backup;
	pData->mbBodyCollideBackup = S().body_collide_backup;
	pData->mbBodyCollideCharacterBackup = S().body_collide_character_backup;
	pData->mbBodyActiveBackup = S().body_active_backup;
	pData->mBodyMatrixBackup = BodyMatrixBackup();

	///////////////////////
	//Attached props
    tLuxProp_AttachedPropListIt attachIt = mlstAttachedProps.begin();
	for(; attachIt != mlstAttachedProps.end(); ++attachIt)
	{
		cLuxProp_AttachedProp attachProp = *(*attachIt);
		attachProp.mpProp = NULL;
        pData->mvAttachedProps.Add(attachProp);
	}

	///////////////////////
	//Connection
	pData->mvConnectedProps.Resize(mvConnectedProps.size());
	for(size_t i=0; i<mvConnectedProps.size(); ++i)
		pData->mvConnectedProps[i].msName = mvConnectedProps[i];

	///////////////////////
	//Mesh Entity
	if(mpMeshEntity)
		pData->mMeshEntity.FromMeshEntity(mpMeshEntity);

	///////////////////////
	//Bodies
	pData->mvBodies.Resize(mvBodies.size());
	for(size_t i=0; i<mvBodies.size(); ++i)
	{
		pData->mvBodies[i].FromBody(mvBodies[i]);
	}

	///////////////////////
	//Joints
	pData->mvJoints.Resize(mvJoints.size());
	for(size_t i=0; i<mvJoints.size(); ++i)
	{
		pData->mvJoints[i].FromJoint(mvJoints[i], pPhysicsWorld);
	}

	///////////////////////
	//Particle Systems
	pData->mvPS.Resize(mvParticleSystems.size());
	for(size_t i=0; i<mvParticleSystems.size(); ++i)
	{
		if(pWorld->ParticleSystemExists(mvParticleSystems[i])==false)
		{
			mvParticleSystems[i] = NULL;
			Warning("particle system %d in %s does not exist anymore!\n",i,GetName().c_str());
		}

		pData->mvPS[i].FromPS(mvParticleSystems[i]);
	}
	
	///////////////////////
	//Lights
	pData->mvLights.Resize(mvLights.size());
	for(size_t i=0; i<mvLights.size(); ++i)
	{
		pData->mvLights[i].FromLight(mvLights[i]);
	}
	
	///////////////////////
	//Sounds
	pData->mvSounds.Resize(mvSoundEntities.size());
	for(size_t i=0; i<mvSoundEntities.size(); ++i)
	{
		pData->mvSounds[i].FromSound(mvSoundEntities[i]);
	}

	///////////////////////
	//Billboards
	pData->mvBillboards.Resize(mvBillboards.size());
	for(size_t i=0; i<mvBillboards.size(); ++i)
	{
		pData->mvBillboards[i].FromBillboard(mvBillboards[i]);
	}

	///////////////////////
	//Interact connections
	for(size_t i=0; i<mvInteractConnections.size(); ++i)
	{
		iLuxInteractConnection *pConn = mvInteractConnections[i];

        iLuxInteractConnection_SaveData *pSaveConn = pConn->CreateSaveData();
		pSaveConn->FromConnection(pConn);
		pData->mvInteractConnections.Add(pSaveConn);
	}
}

//-----------------------------------------------------------------------

void iLuxProp::LoadFromSaveData(iLuxEntity_SaveData* apSaveData)
{
	///////////////////////
	// Init
	OhplA5OnLoad();
	super_class::LoadFromSaveData(apSaveData);
	iLuxProp_SaveData *pData = static_cast<iLuxProp_SaveData*>(apSaveData);

	cWorld *pWorld = mpWorld;
	iPhysicsWorld *pPhysicsWorld = pWorld->GetPhysicsWorld();

	///////////////////////
	//Properties
	OnLoadTransformRef() = pData->m_mtxOnLoadTransform;
	OnLoadScaleRef() = pData->mvOnLoadScale;
	
	S().health = pData->mfHealth;

	Base().check_outside_player = pData->mbCheckOutsidePlayer;

	SetEffectsActive(pData->mbEffectsActive, false);
	Base().effects_alpha = pData->mfEffectsAlpha;

	SetStaticPhysics(pData->mbStaticPhysics);

	Base().moving = pData->mbMoving;
	Base().moving_linear = pData->mbMovingLinear;
	Base().linear.max_speed = pData->mfMoveLinearMaxSpeed;
	Base().linear.acc = pData->mfMoveLinearAcc;
	Base().linear.speed = pData->mfMoveLinearSpeed;
	Base().linear.slowdown = pData->mfMoveLinearSlowdownDist;
	Base().linear.goal[0] = pData->mvMoveLinearGoal.x; Base().linear.goal[1] = pData->mvMoveLinearGoal.y; Base().linear.goal[2] = pData->mvMoveLinearGoal.z;

	Base().moving_angular = pData->mbMovingAngular;
	Base().angular.max_speed = pData->mfMoveAngularMaxSpeed;
	Base().angular.acc = pData->mfMoveAngularAcc;
	Base().angular.speed = pData->mfMoveAngularSpeed;
	Base().angular.slowdown = pData->mfMoveAngularSlowdownDist;
	memcpy(Base().angular.goal, pData->m_mtxMoveAngularGoal.v, sizeof(Base().angular.goal));
	
	Base().angular.no_goal = pData->mbMoveAngularNoGoal;
	Base().angular.no_goal_dir[0] = pData->mvMoveAngularNoGoalDir.x; Base().angular.no_goal_dir[1] = pData->mvMoveAngularNoGoalDir.y; Base().angular.no_goal_dir[2] = pData->mvMoveAngularNoGoalDir.z;
	
	Base().angular.use_offset = pData->mbMoveAngularUseOffset;
	Base().angular.world_offset[0] = pData->mvMoveAngularWorldOffset.x; Base().angular.world_offset[1] = pData->mvMoveAngularWorldOffset.y; Base().angular.world_offset[2] = pData->mvMoveAngularWorldOffset.z;
	Base().angular.local_offset[0] = pData->mvMoveAngularLocalOffset.x; Base().angular.local_offset[1] = pData->mvMoveAngularLocalOffset.y; Base().angular.local_offset[2] = pData->mvMoveAngularLocalOffset.z;

	S().anim_index = pData->mlCurrentNonLoopAnimIndex;
	Str(kOhplA5eStr_AnimCallback) = pData->msAnimCallback;

    ParentBoneOffsetMatrix() = pData->mpParentBoneOffsetMatrix;
    Str(kOhplA5eStr_ParentEntityName) = pData->msParentEntityName;
	Str(kOhplA5eStr_ParentBoneName) = pData->msParentBoneName;

	S().body_mass_backup = pData->mfBodyMassBackup;
	S().body_collide_backup = pData->mbBodyCollideBackup;
	S().body_collide_character_backup = pData->mbBodyCollideCharacterBackup;
	S().body_active_backup = pData->mbBodyActiveBackup;
	BodyMatrixBackup() = pData->mBodyMatrixBackup;

	if(S().body_mass_backup == 0 || S().body_mass_backup < 0 || (S().body_mass_backup == S().body_mass_backup) == false) S().body_mass_backup = 1;
	
	///////////////////////
	//Connections
	mvConnectedProps.resize(pData->mvConnectedProps.Size());
	for(size_t i=0; i<mvConnectedProps.size(); ++i)
		mvConnectedProps[i] = pData->mvConnectedProps[i].msName;

	///////////////////////
	//Mesh Entity
	if(mpMeshEntity)
		pData->mMeshEntity.ToMeshEntity(mpMeshEntity);

	///////////////////////
	//Bodies
	for(size_t i=0; i<mvBodies.size(); ++i)
	{
		pData->mvBodies[i].ToBody(mvBodies[i]);
	}

	///////////////////////
	//Joints
	for(size_t i=0; i<mvJoints.size(); ++i)
	{
		if(pData->mvJoints[i].mbBroken)
		{
			pPhysicsWorld->DestroyJoint(mvJoints[i]);
			mvJoints[i] = NULL;
		}
		else
		{
			pData->mvJoints[i].ToJoint(mvJoints[i]);
		}
	}

	///////////////////////
	//Lights
	for(size_t i=0; i<mvLights.size(); ++i)
	{
		pData->mvLights[i].ToLight(mvLights[i]);
	}
	
	///////////////////////
	//Particle Systems
	int lCount=0;
	for(std::vector<cParticleSystem*>::iterator it = mvParticleSystems.begin(); it != mvParticleSystems.end();)
	{
		cParticleSystem *pPS = *it;

		cEnginePS_SaveData *pSavePS = pData->GetParticleSystem(pPS);
		if(pSavePS)
		{
			pSavePS->ToPS(pPS);
			++it;
		}
		else
		{
			//check if a null was previously saved
			if(pData->mvPS.Size() == mvParticleSystems.size() && pData->mvPS[lCount].msType == "")
			{
				++it;
			}
			//a particle system has been removed.
			else
			{
				pWorld->DestroyParticleSystem(pPS);
				it = mvParticleSystems.erase(it);
			}
		}

		++lCount;
	}

	///////////////////////
	//Sounds
	for(std::vector<cSoundEntity*>::iterator it = mvSoundEntities.begin(); it != mvSoundEntities.end(); )
	{
		cSoundEntity *pSound = *it;
		cEngineSound_SaveData *pSaveSound = pData->GetSoundEntity(pSound);
		if(pSaveSound)
		{
			pSaveSound->ToSound(pSound);
			++it;
		}
		else
		{
			pWorld->DestroySoundEntity(pSound);
			it = mvSoundEntities.erase(it);
		}
	}

	///////////////////////
	//Billboards
	for(size_t i=0; i<mvBillboards.size(); ++i)
	{
		pData->mvBillboards[i].ToBillboard(mvBillboards[i]);
	}

	OhplA5Freeze(this);
}

//-----------------------------------------------------------------------

void iLuxProp::SetupSaveData(iLuxEntity_SaveData *apSaveData)
{
	super_class::SetupSaveData(apSaveData);
	iLuxProp_SaveData *pData = static_cast<iLuxProp_SaveData*>(apSaveData);

	///////////////////////
	//Attached props (want it in setup so it does not mess with set)
	for(size_t i=0; i<pData->mvAttachedProps.Size(); ++i)
	{
		cLuxProp_AttachedProp &attachProp = pData->mvAttachedProps[i];

		AddAndAttachProp(attachProp.msName, attachProp.msFileName, attachProp.m_mtxOffset);
	}

	///////////////////////
	//Interact connections
	for(size_t i=0; i<pData->mvInteractConnections.Size(); ++i)
	{
		iLuxInteractConnection_SaveData *pSaveConn = pData->mvInteractConnections[i];
		iLuxInteractConnection *pConn = pSaveConn->CreateConnection(GetMap());

		if(pConn) mvInteractConnections.push_back(pConn);
	}
	

	

	///////////////////
	// Bone attachment
	if(Str(kOhplA5eStr_ParentBoneName) != "" && Str(kOhplA5eStr_ParentEntityName) != "")
	{
		iLuxEntity * pParentEntity = GetMap()->GetEntityByName(Str(kOhplA5eStr_ParentEntityName));

		if(pParentEntity)
		{	
			cMeshEntity * pParentMeshEntity = pParentEntity->GetMeshEntity();

			if ( pParentMeshEntity )
			{
				mpParentBone = pParentMeshEntity->GetBoneStateFromName( Str(kOhplA5eStr_ParentBoneName) );
			}
		}
	}
}

//-----------------------------------------------------------------------


//////////////////////////////////////////////////////////////////////////
// RUST SHELL: BUTTON, PHOTOCELL, EMOTION STONE, OIL BARREL, LEVER, WHEEL, MULTI SLIDER
//////////////////////////////////////////////////////////////////////////

//-----------------------------------------------------------------------

static int OhplPropRsKind(eLuxPropType aType)
{
	switch(aType)
	{
	case eLuxPropType_Button: return kOhplPrsButton;
	case eLuxPropType_Photocell: return kOhplPrsPhotocell;
	case eLuxPropType_EmotionStone: return kOhplPrsEmotion;
	case eLuxPropType_Lever: return kOhplPrsLever;
	case eLuxPropType_Wheel: return kOhplPrsWheel;
	case eLuxPropType_MultiSlider: return kOhplPrsMulti;
	case eLuxPropType_LevelDoor: return kOhplPrsDoor;
	case eLuxPropType_Item: return kOhplPrsItem;
	case eLuxPropType_Chest: return kOhplPrsChest;
	case eLuxPropType_MoveObject: return kOhplPrsMove;
	case eLuxPropType_SwingDoor: return kOhplPrsSwingDoor;
	case eLuxPropType_Lamp: return kOhplPrsLamp;
	default: return kOhplPrsOil;
	}
}

static const char *OhplPropRsName(eLuxPropType aType)
{
	switch(aType)
	{
	case eLuxPropType_Lever: return "Lever";
	case eLuxPropType_Wheel: return "Wheel";
	case eLuxPropType_LevelDoor: return "LevelDoor";
	case eLuxPropType_Item: return "Item";
	case eLuxPropType_SwingDoor: return "SwingDoor";
	default: return "MultiSlider";
	}
}

static int OhplItemKind(eLuxItemType aType)
{
	switch(aType)
	{
	case eLuxItemType_Coins:	return kOhplGa4cItem_Coins;
	case eLuxItemType_Health:	return kOhplGa4cItem_Health;
	case eLuxItemType_Sanity:	return kOhplGa4cItem_Sanity;
	case eLuxItemType_LampOil:	return kOhplGa4cItem_LampOil;
	case eLuxItemType_Note:		return kOhplGa4cItem_Note;
	case eLuxItemType_Diary:	return kOhplGa4cItem_Diary;
	default:					return kOhplGa4cItem_Other;
	}
}

class cLuxItemHost
{
public:
	cLuxItemHost(cLuxPropRs *apItem, cCamera *apCamera) : mpMesh(apItem->GetMeshEntity()), mpCamera(apCamera), mType(apItem->GetItemType())
	{
		mHost.ctx = this; mHost.show_pickup = &ShowPickup; mHost.sub_mesh_num = &SubMeshNum; mHost.sub_mesh_visible = &SubMeshVisible;
	}
	const OhplGa4cItemHost *Host() const { return &mHost; }

private:
	static cLuxItemHost *Me(void *c) { return (cLuxItemHost*)c; }
	static bool ShowPickup(void *c) { return ohpl_inv_type_show_pickup(Me(c)->mType) != 0; }
	static int SubMeshNum(void *c) { return Me(c)->mpMesh->GetSubMeshEntityNum(); }
	static bool SubMeshVisible(void *c, int i)
	{
		cSubMeshEntity *pSubEnt = Me(c)->mpMesh->GetSubMeshEntity(i);
		return Me(c)->mpCamera->GetFrustum()->CollideBoundingVolume(pSubEnt->GetBoundingVolume()) != eCollision_Outside;
	}

	cMeshEntity *mpMesh;
	cCamera *mpCamera;
	int mType;
	OhplGa4cItemHost mHost;
};

cLuxPropLoaderRs::cLuxPropLoaderRs(const tString& asName, eLuxPropType aPropType) : iLuxPropLoader(asName), mPropType(aPropType)
{
	if(aPropType == eLuxPropType_MoveObject) mbForceFullGameSave = true;
	if(aPropType == eLuxPropType_Lever || aPropType == eLuxPropType_Wheel || aPropType == eLuxPropType_MultiSlider || aPropType == eLuxPropType_LevelDoor || aPropType == eLuxPropType_Item || aPropType == eLuxPropType_SwingDoor)
		mfDefaultMaxFocusDistance = gpBase->mpGameCfg->GetFloat("Player_Interaction", tString(OhplPropRsName(aPropType)) + "_DefaultMaxFocusDist", 0);
}

iLuxProp *cLuxPropLoaderRs::CreateProp(const tString& asName, int alID, cLuxMap *apMap)
{
	return hplNew(cLuxPropRs, (asName, alID, apMap, mPropType) );
}

void cLuxPropLoaderRs::LoadVariables(iLuxProp *apProp, cXmlElement *apRootElem)
{
	cLuxPropRs *pProp = static_cast<cLuxPropRs*>(apProp);
	if(mPropType == eLuxPropType_Item)
	{
		eLuxItemType type = gpBase->mpInventory->GetItemTypeFromString(msEntitySubType);
		ohpl_prs_item_set_type(pProp->mpRs, type, OhplItemKind(type));
	}
	OhplGa4VarsAdapter vars(this);
	ohpl_prs_load_vars(pProp->mpRs, vars.Vars());

	float vData[4];
	bool bFewStates = ohpl_prs_move_data(pProp->mpRs, vData);
	if(mPropType == eLuxPropType_MultiSlider)
	{
		pProp->mSlideData.mfSlideMaxSpeed = vData[0];
		pProp->mSlideData.mfSlideSlowDownFactor = vData[1];
		pProp->mSlideData.mfSlideSpeedFactor = vData[2];
		pProp->mSlideData.mfSlideThrowImpulse = vData[3];
	}
	else if(pProp->IsJoint() || mPropType == eLuxPropType_Chest || mPropType == eLuxPropType_SwingDoor)
	{
		iLuxInteractData_RotateBase *pData = pProp->GetMoveBaseData();
		pData->mfMoveMaxSpeed = vData[0];
		pData->mfMoveSlowDownFactor = vData[1];
		pData->mfMoveSpeedFactor = vData[2];
		pData->mfMoveThrowImpulse = vData[3];
	}
	if(mPropType == eLuxPropType_Lamp)
	{
		OhplGa4Grab g;
		ohpl_prs_grab(pProp->mpRs, &g);
		cLuxInteractData_Grab &grab = pProp->mGrabData;
		grab.mbGrabUseDepth = g.use_depth;
		grab.mfGrabDepth = g.depth;
		grab.mfGrabDepthInc = g.depth_inc;
		grab.mfGrabMinDepth = g.min_depth;
		grab.mfGrabMaxDepth = g.max_depth;
		grab.mvGrabPositionOffset = cVector3f(g.position_offset[0], g.position_offset[1], g.position_offset[2]);
		grab.mvGrabRotationOffset = cVector3f(g.rotation_offset[0], g.rotation_offset[1], g.rotation_offset[2]);
		grab.mfGrabThrowImpulse = g.throw_impulse;
		grab.mbGrabUseOffset = g.use_offset;
		grab.mfGrabMassMul = g.mass_mul;
		grab.mfForceMul = g.force_mul;
		grab.mfTorqueMul = g.torque_mul;
		grab.mbUseRotation = g.use_rotation;
	}
	if(mPropType == eLuxPropType_MoveObject)
	{
		if(ohpl_prs_move_info(pProp->mpRs, 1))
			Error("MoveObjectType '%s' does not exist!\n", GetVarString("MoveObjectType","Linear").c_str());
		if(ohpl_prs_move_info(pProp->mpRs, 2))
			Error("Axis '%s' does not exist!\n", GetVarString("MoveAxis", "y").c_str());
	}
	if(bFewStates)
		Warning("MultiSlider '%s' has fewer than 2 states! It will not function properly!\n", pProp->GetName().c_str());
}

void cLuxPropLoaderRs::LoadInstanceVariables(iLuxProp *apProp, cResourceVarsObject *apInstanceVars)
{
	cLuxPropRs *pProp = static_cast<cLuxPropRs*>(apProp);
	OhplGa4VarsAdapter vars(apInstanceVars);
	OhplGa4Run run(pProp);
	if(mPropType == eLuxPropType_SwingDoor)
	{
		ohpl_prs_sd_load_instance(pProp->mpRs, vars.Vars(), (int)pProp->mvJoints.size(), run.Sink());
		return;
	}
	if(mPropType == eLuxPropType_Lamp)
	{
		OhplGa4EffectsIn env = pProp->Ga4EffectsEnv(true, false);
		ohpl_prs_lamp_load_instance(pProp->mpRs, vars.Vars(), &pProp->Base(), &env, pProp->Ga4Lights(), pProp->Ga4LightNum(), run.Sink());
		return;
	}
	ohpl_prs_load_instance(pProp->mpRs, vars.Vars(), run.Sink());
}

//-----------------------------------------------------------------------

cLuxPropRs::cLuxPropRs(const tString &asName, int alID, cLuxMap *apMap, eLuxPropType aPropType) : iLuxProp(asName, alID, apMap, aPropType)
{
	mpRs = ohpl_prs_new(OhplPropRsKind(aPropType));
	mpMessageCallback = aPropType == eLuxPropType_Chest ? hplNew(cLuxChestMessageCallback, (this)) : NULL;
	for(int i=0; i<3; ++i) mpDamageMeshEntity[i] = NULL;
}

cLuxPropRs::~cLuxPropRs()
{
	for(int i=1; i<3; ++i)
	{
		if(mpDamageMeshEntity[i]) mpWorld->DestroyMeshEntity(mpDamageMeshEntity[i]);
	}
	if(mpMessageCallback) hplDelete(mpMessageCallback);
	ohpl_prs_free(mpRs);
}

void cLuxChestMessageCallback::OnPress(bool abYes)
{
	OhplGa4Run run(mpChest);
	ohpl_prs_chest_press(mpChest->mpRs, abYes, run.Sink());
}

tString cLuxPropRs::RsStr(int alSlot)
{
	size_t n = 0;
	const char *p = (const char*)ohpl_prs_str(mpRs, alSlot, &n);
	return tString(p, n);
}

bool cLuxPropRs::IsJoint()
{
	return GetPropType() == eLuxPropType_Lever || GetPropType() == eLuxPropType_Wheel || GetPropType() == eLuxPropType_MultiSlider;
}

//-----------------------------------------------------------------------

bool cLuxPropRs::CanInteract(iPhysicsBody *apBody)
{
	if(GetPropType() == eLuxPropType_MoveObject) return GetInteractCallback()!="";
	if(GetPropType() == eLuxPropType_SwingDoor) return ohpl_prs_sd_can_interact(mpRs, apBody->GetMass(), GetMap()->BodyIsInDetachableStickyArea(apBody));
	if(GetPropType() == eLuxPropType_Lamp) return ohpl_prs_lamp_can_interact(mpRs, GetInteractCallback() != "");
	return ohpl_prs_can_interact(mpRs, apBody ? apBody->GetMass() : 0.0f, GetDestroyMe());
}

bool cLuxPropRs::OnInteract(iPhysicsBody *apBody, const cVector3f &avPos)
{
	if(GetPropType() == eLuxPropType_MoveObject) return GetInteractCallback()!="";
	if(GetPropType() == eLuxPropType_SwingDoor)
	{
		if(ohpl_prs_sd_get(mpRs, kOhplPrsSdUpdating)) return true;
		if(apBody->GetMass()==0 && ohpl_prs_flag(mpRs, 0))
		{
			for(size_t i=0; i<mvBodies.size(); ++i)
			{
				if(mvBodies[i]->GetMass() > 0)
				{
					apBody = mvBodies[i];
					break;
				}
			}
		}
		if(ohpl_prs_sd_owns_body(mpRs, (size_t)apBody) == false) Error("Could not find swing door data for body '%s'\n", apBody->GetName().c_str());
		GetMap()->DetachBodyFromStickyArea(apBody);
		OhplGa4Run run(this);
		if(ohpl_prs_sd_interact(mpRs, (int)mvJoints.size(), S().show_hints, run.Sink()))
			gpBase->mpHintHandler->Add("EntitySwingDoor", kTranslate("Hints", "EntitySwingDoor"), 0);
		ohpl_a3_setup_interaction(apBody, static_cast<iLuxProp*>(this), avPos.x, avPos.y, avPos.z);
		gpBase->mpPlayer->ChangeState(eLuxPlayerState_InteractSwingDoor);
		return true;
	}
	if(GetPropType() == eLuxPropType_Lamp)
	{
		if(ohpl_prs_lamp_get(mpRs, kOhplPrsLampLit)) return true;
		if(gpBase->mpPlayer->GetTinderboxes()<=0)
		{
			gpBase->mpMessageHandler->SetMessage(kTranslate("Game","NoMoreTinderboxes"), 0);
			return false;
		}
		float fSanityAdd = ohpl_ga4_lamp_sanity_add(gpBase->mpPlayer->GetSanity(), gpBase->mpGlobalDataHandler->GetLightLampMinSanityIncrease(), gpBase->mpGlobalDataHandler->GetLightLampMaxSanityIncrease());
		gpBase->mpPlayer->AddSanity(fSanityAdd, false);
		gpBase->mpPlayer->AddTinderboxes(-1);
		gpBase->mpHelpFuncs->PlayGuiSoundData("ui_use_tinderbox", eSoundEntryType_Gui);
		RunCallbackFunc("OnIgnite");
		SetLit(true, true);
		return true;
	}
	if(GetPropType() == eLuxPropType_Chest)
	{
		const int lCoinsNeeded = ChestCoinsNeeded();
		int lAction = ohpl_prs_chest_interact(mpRs, gpBase->mpPlayer->GetCoins());
		if(lAction == kOhplGa4cChest_NoInteract) return false;
		tWString sText = kTranslate("Game", "InteractChest01")+_W(" ")+cString::ToStringW(lCoinsNeeded)+_W(" ")+kTranslate("Game", "InteractChest02")+_W("\n");
		sText += kTranslate("Game", "InteractChest03")+_W(" ")+cString::ToStringW(gpBase->mpPlayer->GetCoins())+_W("\n");
		if(lAction == kOhplGa4cChest_NoCoins)
		{
			sText += kTranslate("Game", "InteractChest03_NoCoins")+_W("\n");
			gpBase->mpMessageHandler->StartPauseMessage(sText,false, NULL);
		}
		else
		{
			sText += kTranslate("Game", "InteractChest03_Question")+_W("\n");
			gpBase->mpMessageHandler->StartPauseMessage(sText,true, mpMessageCallback);
		}
		return true;
	}
	if(IsJoint())
	{
		bool bPickMoving = apBody->GetMass()==0 && ohpl_prs_flag(mpRs, 0);
		if(bPickMoving)
		{
			if(GetPropType() == eLuxPropType_Wheel) apBody = (iPhysicsBody*)ohpl_prs_joint_body(mpRs);
			else
			{
				for(size_t i=0; i<mvBodies.size(); ++i)
				{
					if(mvBodies[i]->GetMass() > 0)
					{
						apBody = mvBodies[i];
						break;
					}
				}
			}
		}
		OhplGa4Run run(this);
		bool bHint = ohpl_prs_joint_interact(mpRs, S().show_hints, run.Sink());
		switch(GetPropType())
		{
		case eLuxPropType_Lever:
			if(bHint) gpBase->mpHintHandler->Add("EntityLever", kTranslate("Hints", "EntityLever"), 0);
			break;
		case eLuxPropType_Wheel:
			if(bHint) gpBase->mpHintHandler->Add("EntityWheel", kTranslate("Hints", "EntityWheel"), 0);
			break;
		default:
			gpBase->mpHintHandler->Add("EntitySlide", kTranslate("Hints", "EntitySlide"), 0);
		}
		ohpl_a3_setup_interaction(apBody, static_cast<iLuxProp*>(this), avPos.x, avPos.y, avPos.z);
		switch(GetPropType())
		{
		case eLuxPropType_Lever: gpBase->mpPlayer->ChangeState(eLuxPlayerState_InteractLever); ohpl_prs_pid_reset(mpRs, false); break;
		case eLuxPropType_Wheel: gpBase->mpPlayer->ChangeState(eLuxPlayerState_InteractWheel); break;
		default: gpBase->mpPlayer->ChangeState(eLuxPlayerState_InteractSlide); ohpl_prs_pid_reset(mpRs, true);
		}
		return true;
	}

	OhplA5OilHost host = { this, &HostHardMode, &HostLampOil, &HostTotalOil };
	OhplGa4Run run(this);
	if(GetPropType() == eLuxPropType_Item)
	{
		cLuxItemHost itemHost(this, gpBase->mpPlayer->GetCamera());
		ohpl_prs_item_interact(mpRs, itemHost.Host(), run.Sink());
		return true;
	}
	bool bRet = ohpl_prs_interact(mpRs, &host, run.Sink());
	if(GetPropType() == eLuxPropType_EmotionStone)
		gpBase->mpEffectHandler->GetEmotionFlash()->Start(RsStr(kOhplPrsStrTextCat), RsStr(kOhplPrsStrTextEntry), RsStr(kOhplPrsStrSound));
	return bRet;
}

eLuxFocusCrosshair cLuxPropRs::GetFocusCrosshair(iPhysicsBody *apBody, const cVector3f &avPos)
{
	if(GetPropType() == eLuxPropType_Lamp)
	{
		switch(ohpl_prs_lamp_crosshair(mpRs, GetCustomFocusCrossHair()==eLuxFocusCrosshair_Default, GetInteractCallback() != ""))
		{
		case 1: return GetCustomFocusCrossHair();
		case 2: return eLuxFocusCrosshair_Ignite;
		}
		return eLuxFocusCrosshair_Default;
	}
	int lKind = ohpl_prs_crosshair(mpRs);
	if(lKind == 3) return eLuxFocusCrosshair_Pick;
	if(lKind == 4) return eLuxFocusCrosshair_LevelDoor;
	if(lKind == 2) lKind = CanInteract(apBody) ? 1 : 0;
	return lKind == 1 ? eLuxFocusCrosshair_Grab : eLuxFocusCrosshair_Default;
}

tWString cLuxPropRs::GetFocusText()
{
	OhplA5OilHost host = { this, &HostHardMode, &HostLampOil, &HostTotalOil };
	switch(GetPropType())
	{
	case eLuxPropType_Lamp:
		if(CanInteract(GetMainBody()) && ohpl_prs_lamp_get(mpRs, kOhplPrsLampLit) == 0)
			return _W("x ") + cString::ToStringW(gpBase->mpPlayer->GetTinderboxes());
		return _W("");
	case eLuxPropType_Chest:
		if(GetLocked()) return _W("Locked. Costs ")+cString::ToStringW(ChestCoinsNeeded())+_W(" Thalers to open.");
		return _W("");
	case eLuxPropType_LevelDoor:
		return kTranslate("Levels", RsStr(kOhplPrsDoorTextEntry)) + _W("\n");
	case eLuxPropType_EmotionStone:
		if(ohpl_prs_focus(mpRs, &host) == 0) return _W("");
		return gpBase->mpHelpFuncs->ParseString(kTranslate(RsStr(kOhplPrsStrDescCat), RsStr(kOhplPrsStrDescEntry)));
	case eLuxPropType_OilBarrel:
		{
			static const char *vEntries[] = {"OilBarrel_FocusText_Empty", "OilBarrel_FocusText_025", "OilBarrel_FocusText_050", "OilBarrel_FocusText_075", "OilBarrel_FocusText_100"};
			int lTier = ohpl_prs_focus(mpRs, &host);
			return kTranslate("Game", vEntries[lTier < 0 ? 0 : (lTier > 4 ? 4 : lTier)]);
		}
	default:
		return _W("");
	}
}

void cLuxPropRs::OnSetupAfterLoad(cWorld *apWorld)
{
	if(GetPropType() == eLuxPropType_SwingDoor)
	{
		std::vector<size_t> vJoints, vBodies;
		for(size_t i=0; i<mvJoints.size(); ++i) vJoints.push_back((size_t)mvJoints[i]);
		for(size_t i=0; i<mvBodies.size(); ++i) vBodies.push_back((size_t)mvBodies[i]);
		ohpl_prs_sd_setup(mpRs, vJoints.empty() ? NULL : &vJoints[0], (int)vJoints.size(), vBodies.empty() ? NULL : &vBodies[0], (int)vBodies.size());
		SetupDamageMeshes(apWorld);
		return;
	}
	if(GetPropType() == eLuxPropType_Lamp)
	{
		std::vector<size_t> vLights;
		for(size_t i=0; i<mvLights.size(); ++i) vLights.push_back((size_t)static_cast<iEntity3D*>(mvLights[i]));
		ohpl_prs_lamp_hw(mpRs, vLights.empty() ? NULL : &vLights[0], (int)vLights.size(), mvEffectLightData.empty() ? NULL : mvEffectLightData[0].mOnColor.v, &Base());
		return;
	}
	if(GetPropType() == eLuxPropType_MoveObject)
	{
		iPhysicsBody *pBody = GetMainBody();
		cVector3f vLocalMin(0), vLocalMax(0);
		if(ohpl_prs_move_info(mpRs, 0) == eLuxMoveObjectType_Linear)
		{
			vLocalMin = pBody->GetBoundingVolume()->GetLocalMin();
			vLocalMax = pBody->GetBoundingVolume()->GetLocalMax();
		}
		ohpl_prs_move_setup(mpRs, pBody->GetLocalMatrix().v, vLocalMin.v, vLocalMax.v);
		return;
	}
	if(GetPropType() == eLuxPropType_Chest)
	{
		for(size_t i=0; i< mvJoints.size(); ++i)
		{
			iPhysicsJoint *pJoint = mvJoints[i];
			if(pJoint->GetType() != ePhysicsJointType_Hinge) continue;
			iPhysicsJointHinge *pHingeJoint = static_cast<iPhysicsJointHinge*>(pJoint);
			pHingeJoint->SetStickyMinLimit(true);
			pHingeJoint->SetStickyMaxLimit(true);
			cLuxChestJointData data;
			data.mpHingeJoint = pHingeJoint;
			data.mpChildBody = pJoint->GetChildBody();
			data.mfMaxAngle = pHingeJoint->GetMaxAngle();
			mvChestJoints.push_back(data);
		}
		SetLocked(true,false);
		return;
	}
	if(IsJoint() == false) return;
	const bool bSlider = GetPropType() == eLuxPropType_MultiSlider;
	iPhysicsJoint *pJoint = mvJoints[0];
	if(pJoint->GetType() != (bSlider ? ePhysicsJointType_Slider : ePhysicsJointType_Hinge))
	{
		Error("%s %s does not have a hinge joint!\n", OhplPropRsName(GetPropType()), GetName().c_str());
		return;
	}
	OhplGa4Run run(this);
	ohpl_prs_joint_setup(mpRs, (size_t)pJoint, run.Sink());
}

void cLuxPropRs::UpdatePropSpecific(float afTimeStep)
{
	OhplGa4Run run(this);
	if(GetPropType() == eLuxPropType_SwingDoor)
	{
		ohpl_prs_sd_update(mpRs, (int)mvJoints.size(), afTimeStep, IsInteractedWith(), run.Sink());
		return;
	}
	if(GetPropType() == eLuxPropType_Lamp)
	{
		if(ohpl_prs_lamp_get(mpRs, kOhplPrsLampConnSetup) == 0) SetupLampLightConnection();
		return;
	}
	if(GetPropType() == eLuxPropType_MoveObject)
	{
		tString sArea = RsStr(kOhplPrsMoveArea);
		if(sArea != "")
		{
			iLuxArea *pArea = static_cast<iLuxArea*>(GetMap()->GetEntityByName(sArea));
			if(pArea)
			{
				SetAngularOffsetPos(pArea->GetPosition());
			}
			else
			{
				Error("Angular offset area '%s' does not exist!\n", sArea.c_str());
			}
			ohpl_prs_set_str(mpRs, kOhplPrsMoveArea, NULL, 0);
		}
		ohpl_prs_move_update(mpRs, &Base(), GetMainBody()->GetLocalMatrix().v, run.Sink());
		return;
	}
	if(IsJoint())
	{
		ohpl_prs_joint_update(mpRs, afTimeStep, IsInteractedWith(), run.Sink());
		return;
	}
	if(GetPropType() == eLuxPropType_Item)
	{
		if(GetInteractionDisabled()) return;
		cCamera *pCam = gpBase->mpPlayer->GetCamera();
		cVector3f vCameraPos = pCam->GetPosition();
		cVector3f vBodyPos = mvBodies[0]->GetLocalPosition();
		vCameraPos.y=0;
		vBodyPos.y =0;
		cLuxItemHost itemHost(this, pCam);
		ohpl_prs_item_update(mpRs, afTimeStep, vCameraPos.v, vBodyPos.v, itemHost.Host(), run.Sink());
		return;
	}
	if(GetPropType() == eLuxPropType_LevelDoor)
	{
		ohpl_prs_update(mpRs, afTimeStep, NULL, run.Sink());
		return;
	}
	if(GetPropType() != eLuxPropType_Photocell) return;
	OhplA5PhotoHost host = { this, &HostBounds, &HostLightAt, &HostIllumination };
	ohpl_prs_update(mpRs, afTimeStep, &host, run.Sink());
}

float cLuxPropRs::OnInteractDebugDraw(cGuiSet *apSet,iFontData *apFont, float afStartY)
{
	if(GetPropType() != eLuxPropType_Wheel) return afStartY;
	float vWheel[3];
	ohpl_prs_wheel(mpRs, vWheel);
	apSet->DrawFont(apFont,cVector3f(5,afStartY,5),12,cColor(1,1),_W("WheelAngle: %f, Max: %f, Min: %f"),cMath::ToDeg(vWheel[0]),
						cMath::ToDeg(vWheel[2]),cMath::ToDeg(vWheel[1]));
	return afStartY + 13.0f;
}

void cLuxPropRs::OnConnectionStateChange(iLuxEntity *apEntity, int alState)
{
	if(GetPropType() == eLuxPropType_SwingDoor)
	{
		OhplGa4Run run(this);
		ohpl_prs_sd_conn(mpRs, (int)mvJoints.size(), alState, run.Sink());
		return;
	}
	if(GetPropType() == eLuxPropType_Lamp)
	{
		OhplGa4EffectsIn env = Ga4EffectsEnv(true, true);
		OhplGa4Run run(this);
		ohpl_prs_lamp_conn_state(mpRs, &Base(), &env, Ga4Lights(), Ga4LightNum(), alState, run.Sink());
		return;
	}
	if(GetPropType() == eLuxPropType_MoveObject)
	{
		OhplGa4Run run(this);
		ohpl_prs_move_conn(mpRs, &Base(), GetMainBody()->GetLocalMatrix().v, alState, run.Sink());
		return;
	}
	if(GetPropType() == eLuxPropType_Chest)
	{
		SetLocked(ohpl_prs_chest_conn_locked(alState), true);
		return;
	}
	OhplGa4Run run(this);
	ohpl_prs_conn(mpRs, alState, run.Sink());
}

//-----------------------------------------------------------------------

void cLuxPropRs::SetSwitchedOn(bool abX, bool abUseEffects)
{
	OhplGa4Run run(this);
	ohpl_prs_set_on(mpRs, abX, abUseEffects, run.Sink());
}

void cLuxPropRs::SetCanBeSwitchedOn(bool abX)
{
	ohpl_prs_set_can(mpRs, false, abX);
}

void cLuxPropRs::SetCanBeSwitchedOff(bool abX)
{
	ohpl_prs_set_can(mpRs, true, abX);
}

void cLuxPropRs::SetStuckState(int alState, bool abEffects)
{
	OhplGa4Run run(this);
	ohpl_prs_set_stuck(mpRs, alState, abEffects, run.Sink());
}

void cLuxPropRs::SetInteractionDisablesStuck(bool abX)
{
	ohpl_prs_set_disables(mpRs, abX);
}

int cLuxPropRs::GetLeverState()
{
	return ohpl_prs_lever_state(mpRs);
}

void cLuxPropRs::SetAngle(float afX, bool abAutoMoveToAngle)
{
	OhplGa4Run run(this);
	ohpl_prs_set_angle(mpRs, afX, abAutoMoveToAngle, run.Sink());
}

float cLuxPropRs::GetMinLimit()
{
	float vWheel[3] = {0, 0, 0};
	ohpl_prs_wheel(mpRs, vWheel);
	return vWheel[1];
}

float cLuxPropRs::GetMaxLimit()
{
	float vWheel[3] = {0, 0, 0};
	ohpl_prs_wheel(mpRs, vWheel);
	return vWheel[2];
}

void cLuxPropRs::SetChangeStateCallback(const tString &asCallback)
{
	ohpl_prs_set_str(mpRs, kOhplPrsStrMultiCallback, (const unsigned char*)asCallback.data(), asCallback.size());
}

void cLuxPropRs::MoveToState(float afState, float afAcc, float afMaxSpeed, float afSlowdownDist, bool abResetSpeed)
{
	OhplGa4Run run(this);
	ohpl_prs_move_to_state(mpRs, &Base(), afState, afAcc, afMaxSpeed, afSlowdownDist, abResetSpeed, run.Sink());
}

void cLuxPropRs::MoveToState(float afState)
{
	OhplGa4Run run(this);
	ohpl_prs_move_to_state_auto(mpRs, &Base(), GetMainBody()->GetLocalMatrix().v, afState, run.Sink());
}

void cLuxPropRs::SetAngularOffsetPos(const cVector3f& avWorldPos)
{
	ohpl_prs_move_set_offset(mpRs, avWorldPos.v);
}

float cLuxPropRs::GetMoveState()
{
	return ohpl_prs_move_get_state(mpRs, GetMainBody()->GetLocalMatrix().v);
}

void cLuxPropRs::OnStartMove()
{
	ohpl_prs_move_start(mpRs);
}

void cLuxPropRs::SetLocked(bool abLocked, bool abEffects)
{
	if(GetPropType() == eLuxPropType_SwingDoor)
	{
		OhplGa4Run run(this);
		ohpl_prs_sd_set_locked(mpRs, (int)mvJoints.size(), abLocked, abEffects, run.Sink());
		return;
	}
	if(GetPropType() != eLuxPropType_Chest)
	{
		ohpl_prs_door_set_locked(mpRs, abLocked);
		return;
	}
	std::vector<float> vMaxAngles;
	for(size_t i=0; i<mvChestJoints.size(); ++i) vMaxAngles.push_back(mvChestJoints[i].mfMaxAngle);
	OhplGa4Run run(this);
	ohpl_prs_chest_set_locked(mpRs, abLocked, vMaxAngles.empty() ? NULL : &vMaxAngles[0], (int)vMaxAngles.size(), run.Sink());
}

bool cLuxPropRs::GetLocked()
{
	if(GetPropType() == eLuxPropType_SwingDoor) return ohpl_prs_sd_get(mpRs, kOhplPrsSdLocked) != 0;
	return ohpl_prs_door_locked(mpRs);
}

void cLuxPropRs::SetClosed(bool abClosed, bool abEffects)
{
	OhplGa4Run run(this);
	ohpl_prs_sd_set_closed(mpRs, (int)mvJoints.size(), abClosed, abEffects, run.Sink());
}

bool cLuxPropRs::GetClosed(){ return ohpl_prs_sd_get(mpRs, kOhplPrsSdClosed) != 0; }
int cLuxPropRs::GetDoorState(){ return ohpl_prs_sd_state(mpRs); }
void cLuxPropRs::SetDisableAutoClose(bool abX){ ohpl_prs_sd_set(mpRs, kOhplPrsSdAutoCloseOff, abX); }
bool cLuxPropRs::GetDisableAutoClose(){ return ohpl_prs_sd_get(mpRs, kOhplPrsSdAutoCloseOff) != 0; }
bool cLuxPropRs::IsBroken(){ return ohpl_prs_sd_get(mpRs, kOhplPrsSdBroken) != 0; }

void cLuxPropRs::SetCurrentDamageLevel(int alX)
{
	OhplGa4Run run(this);
	ohpl_prs_sd_damage_level(mpRs, alX, run.Sink());
}

void cLuxPropRs::SetOpenAmount(float afOpenAmount, float afDuration, bool abGoTowardsMaxAngle)
{
	OhplGa4Run run(this);
	ohpl_prs_sd_open_amount(mpRs, (int)mvJoints.size(), afOpenAmount, afDuration, abGoTowardsMaxAngle, run.Sink());
}

cMeshEntity* cLuxPropRs::GetEffectMeshEntity()
{
	if(GetPropType() != eLuxPropType_SwingDoor) return mpMeshEntity;
	int lMesh = ohpl_prs_sd_get(mpRs, kOhplPrsSdMesh);
	return lMesh < 0 ? NULL : mpDamageMeshEntity[lMesh];
}

void cLuxPropRs::ImplementedOnSetActive(bool abX)
{
	if(GetPropType() != eLuxPropType_SwingDoor) return;
	for(int i=0; i<3; ++i)
	{
		if(mpDamageMeshEntity[i])
		{
			bool bActive = abX ? ohpl_prs_sd_get(mpRs, kOhplPrsSdMesh)==i : false;
			mpDamageMeshEntity[i]->SetVisible(bActive);
			mpDamageMeshEntity[i]->SetActive(bActive);
		}
	}
}

void cLuxPropRs::OnHealthChange()
{
	if(GetPropType() != eLuxPropType_SwingDoor) return;
	bool bHasMain = false;
	for(size_t i=0; i<mvBodies.size(); ++i)
	{
		if(mvBodies[i]->GetMass()!=0) bHasMain = true;
	}
	OhplGa4Run run(this);
	ohpl_prs_sd_health(mpRs, S().health, bHasMain, run.Sink());
}

void cLuxPropRs::OnResetProperties()
{
	if(GetPropType() != eLuxPropType_SwingDoor) return;
	{
		OhplGa4Run run(this);
		ohpl_prs_sd_reset(mpRs, (int)mvJoints.size(), run.Sink());
	}
	SetDoorBodiesActive(true);
}

void cLuxPropRs::SetDoorBodiesActive(bool abActive)
{
	for(size_t i=0; i<mvBodies.size(); ++i)
	{
		iPhysicsBody *pBody = mvBodies[i];
		if(pBody->GetMass()==0) continue;
		pBody->SetActive(abActive);
		cEntity3DIterator entIt = pBody->GetChildIterator();
		while(entIt.HasNext())
		{
			iEntity3D *pEntity = entIt.Next();
			for(int j=0; j<mpMeshEntity->GetSubMeshEntityNum(); ++j)
			{
				cSubMeshEntity *pMeshEnt = mpMeshEntity->GetSubMeshEntity(j);
				if((iEntity3D*)pMeshEnt == pEntity)
				{
					pMeshEnt->SetActive(abActive);
					pMeshEnt->SetVisible(abActive);
				}
			}
		}
	}
}

void cLuxPropRs::SetupDamageMeshes(cWorld *apWorld)
{
	iPhysicsBody *pDynBody = NULL;
	for(size_t i=0; i<mvBodies.size(); ++i)
	{
		if(mvBodies[i]->GetMass()!=0)
		{
			pDynBody = mvBodies[i];
			break;
		}
	}
	cMatrixf mtxInvDynBody = pDynBody ? cMath::MatrixInverse(pDynBody->GetLocalMatrix()) : cMatrixf::Identity;
	cMeshManager *pMeshManager = gpBase->mpEngine->GetResources()->GetMeshManager();
	mpDamageMeshEntity[0] = mpMeshEntity;
	for(int i=0; i<2; ++i)
	{
		tString sMesh = RsStr(kOhplPrsSdDamageMesh1 + i);
		if(sMesh=="") continue;
		cMesh *pMesh = pMeshManager->CreateMesh(sMesh);
		if(pMesh==NULL)
		{
			Error("Could not load damage mesh '%s' for '%s'\n", sMesh.c_str(), Str(kOhplA5eStr_FileName).c_str());
			continue;
		}
		cMeshEntity *pDamageEntity = apWorld->CreateMeshEntity(GetName()+"damage"+cString::ToString(i+1),pMesh);
		pDamageEntity->SetMatrix(mpMeshEntity->GetLocalMatrix());
		for(int sub=0; sub < pDamageEntity->GetSubMeshEntityNum(); ++sub)
		{
			cSubMeshEntity *pDamSubEnt = pDamageEntity->GetSubMeshEntity(sub);
			int lIdx = mpMeshEntity->GetMesh()->GetSubMeshIndex(pDamSubEnt->GetSubMesh()->GetName());
			if(lIdx < 0)
			{
				if(pDynBody)
				{
					cMatrixf mtxWorld = cMath::MatrixMul(OnLoadTransformRef(), pDamSubEnt->GetLocalMatrix());
					pDamSubEnt->SetMatrix(cMath::MatrixMul(mtxInvDynBody, mtxWorld));
					pDynBody->AddChild(pDamSubEnt);
				}
				continue;
			}
			cSubMeshEntity *pBaseSubEnt = mpMeshEntity->GetSubMeshEntity(lIdx);
			pDamSubEnt->SetMatrix(pBaseSubEnt->GetLocalMatrix());
			if(pBaseSubEnt->GetEntityParent()) pBaseSubEnt->GetEntityParent()->AddChild(pDamSubEnt);
		}
		pDamageEntity->SetVisible(false);
		pDamageEntity->SetActive(false);
		mpDamageMeshEntity[i+1] = pDamageEntity;
	}
}

void cLuxPropRs::SetLit(bool abX, bool abUseEffects)
{
	OhplGa4EffectsIn env = Ga4EffectsEnv(abX, abUseEffects);
	OhplGa4Run run(this);
	ohpl_prs_lamp_set_lit(mpRs, &Base(), &env, Ga4Lights(), Ga4LightNum(), abX, abUseEffects, run.Sink());
}

bool cLuxPropRs::GetLit(){ return ohpl_prs_lamp_get(mpRs, kOhplPrsLampLit) != 0; }
bool cLuxPropRs::CanBeIgnitByPlayer(){ return ohpl_prs_lamp_can_ignite(mpRs); }
void cLuxPropRs::SetCanBeLitByPlayer(bool abX){ ohpl_prs_lamp_set(mpRs, kOhplPrsLampCanBeLit, abX); }

void cLuxPropRs::FadeTo(float afR, float afG, float afB, float afA, float afRadius, float afTime)
{
	const float vWanted[4] = { afR, afG, afB, afA };
	OhplGa4Run run(this);
	ohpl_prs_lamp_fade(mpRs, vWanted, afRadius, afTime, run.Sink());
}

void cLuxPropRs::SetupSaveData(iLuxEntity_SaveData *apSaveData)
{
	super_class::SetupSaveData(apSaveData);
	if(GetPropType() == eLuxPropType_Lamp) SetupLampLightConnection();
}

void cLuxPropRs::SetupLampLightConnection()
{
	tString sLight = RsStr(0);
	if(sLight != "")
	{
		iLight *pConnectionLight = NULL;
		cLightListIterator lightIt = mpWorld->GetLightIterator();
		while(lightIt.HasNext())
		{
			iLight *pLight = lightIt.Next();
			if(pLight->GetEntityParent() == NULL && pLight->GetName() == sLight)
			{
				pConnectionLight = pLight;
				break;
			}
		}
		if(pConnectionLight)
		{
			void *pConn = GetMap()->AddLampLightConnection(mpRs, pConnectionLight, ohpl_prs_lamp_amount(mpRs), ohpl_prs_lamp_get(mpRs, kOhplPrsLampUseOnColor) != 0, ohpl_prs_lamp_get(mpRs, kOhplPrsLampUseSpec) != 0);
			ohpl_prs_lamp_set_conn(mpRs, (OhplLampConn*)pConn);
		}
		else
		{
			Error("Light '%s' that is connected to lamp '%s' does not exist!\n", sLight.c_str(), GetName().c_str());
		}
	}
	ohpl_prs_lamp_set(mpRs, kOhplPrsLampConnSetup, true);
}

bool cLuxPropRs::Ga4DoorOp(const OhplGa4Op &aOp)
{
	switch(aOp.code)
	{
	case kOhplGa4Op_PlaySound:
		{
			static const char *vName[] = {"CloseOn", "CloseOff", "LockedOn", "LockedOff", "InteractLocked"};
			if(aOp.i >= 0 && aOp.i < 5) PlaySound(vName[aOp.i], RsStr(aOp.i), true, true);
		}
		return true;
	case kOhplGa4Op_DoorDamageLevel:
		for(int i=0; i<3; ++i)
		{
			if(mpDamageMeshEntity[i])
			{
				bool bActive = aOp.i==i;
				mpDamageMeshEntity[i]->SetVisible(bActive);
				mpDamageMeshEntity[i]->SetActive(bActive);
			}
		}
		return true;
	case kOhplGa4Op_DoorDisableBodies:
		SetDoorBodiesActive(false);
		return true;
	case kOhplGa4Op_DoorBrokenEntity:
		{
			iPhysicsBody *pMainBody = NULL;
			int lMainBodyIdx = -1;
			for(size_t i=0; i<mvBodies.size(); ++i)
			{
				if(mvBodies[i]->GetMass()!=0)
				{
					pMainBody = mvBodies[i];
					lMainBodyIdx = (int)i;
				}
			}
			tString sBroken = RsStr(kOhplPrsSdBrokenEntity);
			if(pMainBody && sBroken != "")
			{
				cMatrixf mtxInvLocalBody = cMath::MatrixInverse(mvBodyExtraData[lMainBodyIdx].m_mtxLocalTransform);
				cMatrixf mtxEntity = cMath::MatrixMul(pMainBody->GetLocalMatrix(), mtxInvLocalBody);
				GetMap()->ResetLatestEntity();
				GetMap()->CreateEntity(GetName() + "_broken", sBroken, mtxEntity, OnLoadScaleRef());
				iLuxEntity *pEntity = GetMap()->GetLatestEntity();
				if(pEntity && pEntity->GetEntityType() == eLuxEntityType_Prop)
				{
					ohpl_prs_sd_set(mpRs, kOhplPrsSdBrokenId, pEntity->GetID());
					iLuxProp *pProp = static_cast<iLuxProp*>(pEntity);
					for(int i=0; i< pProp->GetBodyNum(); ++i)
					{
						iPhysicsBody *pNewBody = pProp->GetBody(i);
						cVector3f vNewBodyCenter = cMath::MatrixMul(pNewBody->GetLocalMatrix(), pNewBody->GetMassCentre());
						cVector3f vMainVel = pMainBody->GetLinearVelocity();
						cVector3f vOrigin = mtxEntity.GetTranslation();
						cVector3f vImpulse;
						ohpl_ga4_break_impulse(vNewBodyCenter.v, vOrigin.v, ohpl_prs_sd_break_impulse(mpRs), vMainVel.v, vImpulse.v);
						pNewBody->AddImpulse(vImpulse);
					}
				}
			}
		}
		return true;
	case kOhplGa4Op_RunBreakCallback:
		RunCallbackFunc("Break");
		return true;
	case kOhplGa4Op_DoorDestroyBroken:
		{
			iLuxEntity *pEntity = GetMap()->GetEntityByID(aOp.i);
			if(pEntity) GetMap()->DestroyEntity(pEntity);
		}
		return true;
	case kOhplGa4Op_DoorEffects:
		{
			iPhysicsBody *pMainBody = NULL;
			for(size_t i=0; i<mvBodies.size(); ++i)
			{
				if(mvBodies[i]->GetMass()!=0) pMainBody = mvBodies[i];
			}
			tString sSound = RsStr(aOp.i==2 ? kOhplPrsSdBreakSound : kOhplPrsSdDamageSound);
			tString sPS = RsStr(aOp.i==2 ? kOhplPrsSdBreakPs : kOhplPrsSdDamagePs);
			if(pMainBody)
			{
				if(sSound != "")
				{
					cSoundEntity *pSound = mpWorld->CreateSoundEntity(GetName() + "_BreakSound", sSound, true);
					if(pSound) pSound->SetPosition(pMainBody->GetLocalPosition());
				}
				if(sPS != "")
				{
					cParticleSystem *pPS = mpWorld->CreateParticleSystem(GetName() + "_BreakPS", sPS,1);
					if(pPS) pPS->SetMatrix(pMainBody->GetLocalMatrix());
				}
			}
		}
		return true;
	}
	return false;
}

void cLuxPropRs::SetLockedSound(const tString& asSound)
{
	ohpl_prs_set_str(mpRs, kOhplPrsDoorLockedSound, (const unsigned char*)asSound.data(), asSound.size());
}

void cLuxPropRs::SetLockedText(const tString& asCat, const tString& asEntry)
{
	ohpl_prs_set_str(mpRs, kOhplPrsDoorLockedCat, (const unsigned char*)asCat.data(), asCat.size());
	ohpl_prs_set_str(mpRs, kOhplPrsDoorLockedEntry, (const unsigned char*)asEntry.data(), asEntry.size());
}

eLuxItemType cLuxPropRs::GetItemType()
{
	return (eLuxItemType)(int)ohpl_prs_item_get(mpRs, 0);
}

float cLuxPropRs::GetAmount()
{
	return ohpl_prs_item_get(mpRs, 1);
}

int cLuxPropRs::GetSpawnContainerID()
{
	return (int)ohpl_prs_item_get(mpRs, 2);
}

void cLuxPropRs::SetSpawnContainerID(int alX)
{
	ohpl_prs_item_set_spawn(mpRs, alX);
}

tString cLuxPropRs::GetStringVal(){ return RsStr(kOhplPrsItemVal); }
tString cLuxPropRs::GetImageFile(){ return RsStr(kOhplPrsItemImage); }
tString cLuxPropRs::GetPickSound(){ return RsStr(kOhplPrsItemPickSound); }
tString cLuxPropRs::GetSubItemTypeName(){ return RsStr(kOhplPrsItemSubType); }

//-----------------------------------------------------------------------

bool cLuxPropRs::HostHardMode(void *apCtx)
{
	return gpBase->mbHardMode;
}

float cLuxPropRs::HostLampOil(void *apCtx)
{
	return gpBase->mpPlayer->GetLampOil();
}

float cLuxPropRs::HostTotalOil(void *apCtx)
{
	float fTotalOil = gpBase->mpPlayer->GetLampOil();
	for(int i=0; i<gpBase->mpInventory->GetItemNum(); ++i)
	{
		cLuxInventory_Item *pItem = gpBase->mpInventory->GetItem(i);
		if(OhplInvType(pItem) != eLuxItemType_LampOil) continue;
		fTotalOil += OhplInvAmount(pItem) * (float)OhplInvCount(pItem);
	}
	return fTotalOil;
}

void cLuxPropRs::HostBounds(void *apCtx, float *apSize, float *apCenter)
{
	cBoundingVolume *pBV = static_cast<cLuxPropRs*>(apCtx)->mpMeshEntity->GetBoundingVolume();
	cVector3f vSize = pBV->GetSize();
	cVector3f vCenter = pBV->GetWorldCenter();
	memcpy(apSize, vSize.v, sizeof(float) * 3);
	memcpy(apCenter, vCenter.v, sizeof(float) * 3);
}

float cLuxPropRs::HostLightAt(void *apCtx, const float *apPos)
{
	return gpBase->mpMapHelper->GetLightLevelAtPos(cVector3f(apPos[0], apPos[1], apPos[2]));
}

bool cLuxPropRs::HostIllumination(void *apCtx, float *apOut)
{
	cMeshEntity *pMesh = static_cast<cLuxPropRs*>(apCtx)->mpMeshEntity;
	if(pMesh == NULL) return false;
	*apOut = pMesh->GetIlluminationAmount();
	return true;
}

//-----------------------------------------------------------------------

void cLuxPropRs::Ga4ApplyOp(const OhplGa4Op &aOp)
{
	if(GetPropType() == eLuxPropType_SwingDoor && Ga4DoorOp(aOp)) return;
	const bool bMulti = GetPropType() == eLuxPropType_MultiSlider;
	switch(aOp.code)
	{
	case kOhplA5Op_ConnState:
		ConnectionStateChange(aOp.i);
		break;
	case kOhplA5Op_SetEffects:
		SetEffectsActive(aOp.i != 0, aOp.j != 0);
		break;
	case kOhplA5Op_PhotoIllum:
		mpMeshEntity->SetIlluminationAmount(aOp.f[0]);
		break;
	case kOhplA5Op_OilSound:
		if(aOp.i == kOhplA5Snd_Empty) PlaySound("EmptyBarell", RsStr(kOhplPrsStrOilEmpty), true, false);
		else PlaySound("FillLantern", RsStr(kOhplPrsStrOilFill), true, false);
		break;
	case kOhplA5Op_OilSetLamp:
		gpBase->mpPlayer->SetLampOil(aOp.f[0]);
		break;
	case kOhplA5Op_OilMessage:
		{
			const char *sEntry = "OilBarrel_Empty";
			switch(aOp.i)
			{
			case kOhplA5Msg_LanternFull:	sEntry = "OilBarrel_LanternFull"; break;
			case kOhplA5Msg_RefillFull:		sEntry = "OilBarrel_Refill_Full"; break;
			case kOhplA5Msg_Refill025:		sEntry = "OilBarrel_Refill_Amount_025"; break;
			case kOhplA5Msg_Refill050:		sEntry = "OilBarrel_Refill_Amount_050"; break;
			case kOhplA5Msg_Refill075:		sEntry = "OilBarrel_Refill_Amount_075"; break;
			case kOhplA5Msg_Refill100:		sEntry = "OilBarrel_Refill_Amount_100"; break;
			}
			gpBase->mpMessageHandler->SetMessage(kTranslate("Game", sEntry), 0);
		}
		break;
	case kOhplA5Op_DoorLockedFeedback:
		gpBase->mpHelpFuncs->PlayGuiSoundData(RsStr(kOhplPrsDoorLockedSound),eSoundEntryType_World);
		if(RsStr(kOhplPrsDoorLockedCat) != "" && RsStr(kOhplPrsDoorLockedEntry) != "")
		{
			gpBase->mpMessageHandler->SetMessage(kTranslate(RsStr(kOhplPrsDoorLockedCat), RsStr(kOhplPrsDoorLockedEntry)), 0);
		}
		break;
	case kOhplA5Op_DoorChangeMap:
		gpBase->mpMapHandler->ChangeMap(RsStr(kOhplPrsDoorMapFile),RsStr(kOhplPrsDoorStartPos), RsStr(kOhplPrsDoorEnter), RsStr(kOhplPrsDoorExit));
		break;
	case kOhplGa4cOp_ChestHingeMin:
		mvChestJoints[aOp.i].mpHingeJoint->SetMinAngle(aOp.f[0]);
		break;
	case kOhplGa4cOp_ChestHingeMax:
		mvChestJoints[aOp.i].mpHingeJoint->SetMaxAngle(aOp.f[0]);
		break;
	case kOhplGa4cOp_ChestHingeSticky:
		mvChestJoints[aOp.i].mpHingeJoint->SetStickyMinLimit(false);
		mvChestJoints[aOp.i].mpHingeJoint->SetStickyMaxLimit(false);
		break;
	case kOhplGa4cOp_ChestAddForce:
		mvChestJoints[aOp.i].mpChildBody->AddForce(cVector3f(0,1,0));
		break;
	case kOhplGa4cOp_ChestPay:
		gpBase->mpPlayer->AddCoins(aOp.i);
		break;
	case kOhplGa4cOp_ChestUnlock:
		SetLocked(false, true);
		break;
	case kOhplGa4cOp_ChestLog:
		ProgLog(eLuxProgressLogLevel_Medium, "Opened chest "+ GetName());
		break;
	case kOhplGa4cOp_ChestCompletion:
		GetMap()->AddCompletionAmount(gpBase->mpCompletionCountHandler->mlChestCompletionValue);
		break;
	case kOhplGa4cOp_ChestSound:
		gpBase->mpHelpFuncs->PlayGuiSoundData("gameplay_open_chest", eSoundEntryType_Gui);
		break;
	case kOhplGa4cOp_ItemAdd:
		gpBase->mpInventory->AddItem(GetName(), GetItemType(), RsStr(kOhplPrsItemSubType), RsStr(kOhplPrsItemImage), GetAmount(), RsStr(kOhplPrsItemVal), RsStr(kOhplPrsItemExtraVal), ohpl_prs_item_remove_ptr(mpRs));
		break;
	case kOhplGa4cOp_ItemDestroy:
		GetMap()->DestroyEntity(this);
		break;
	case kOhplGa4cOp_ItemPickSound:
		gpBase->mpHelpFuncs->PlayGuiSoundData("ui/pick_"+RsStr(kOhplPrsItemPickSound), eSoundEntryType_World);
		break;
	case kOhplGa4cOp_ItemPickMessage:
		gpBase->mpMessageHandler->SetMessage(kTranslate("Inventory", "PickedUp")+_W(" ")+kTranslate("Inventory","ItemName_"+RsStr(kOhplPrsItemSubType)), 0);
		break;
	case kOhplGa4cOp_ItemCallback:
		RunCallbackFunc("OnPickup");
		break;
	case kOhplGa4cOp_ItemFlash:
		gpBase->mpEffectRenderer->AddFlashObject(mpMeshEntity->GetSubMeshEntity(aOp.i), aOp.f[0]);
		break;
	case kOhplGa4Op_LampLightVisible:
		mvLights[aOp.i]->SetVisible(true);
		break;
	case kOhplGa4Op_PlaySound:
		PlaySound(tString(OhplPropRsName(GetPropType())) + "Stuck", RsStr(bMulti ? kOhplPrsStrMultiStuck : kOhplPrsStrStuck), true, true);
		break;
	case kOhplGa4Op_LimitSound:
		if(aOp.j)
		{
			tString sSound = RsStr(aOp.i == 1 ? kOhplPrsStrMaxLimit : kOhplPrsStrMinLimit);
			if(sSound != "")
			{
				cSoundEntity *pSound = GetMap()->GetWorld()->CreateSoundEntity(tString(OhplPropRsName(GetPropType())) + "Sound", sSound, true);
				if(pSound) pSound->SetPosition(cVector3f(aOp.v[0], aOp.v[1], aOp.v[2]));
			}
		}
		break;
	case kOhplGa4Op_ChangeSound:
		if(aOp.j && RsStr(kOhplPrsStrChangeSound) != "")
		{
			cSoundEntity *pSound = GetMap()->GetWorld()->CreateSoundEntity("MultiSliderSound", RsStr(kOhplPrsStrChangeSound), true);
			if(pSound) pSound->SetPosition(cVector3f(aOp.v[0], aOp.v[1], aOp.v[2]));
		}
		break;
	case kOhplGa4Op_RunChangeCallback:
		if(RsStr(kOhplPrsStrMultiCallback) != "")
		{
			GetMap()->RunScript(RsStr(kOhplPrsStrMultiCallback) + "(\""+GetName()+"\", "+cString::ToString(aOp.i)+")");
		}
		break;
	default:
		iLuxProp::Ga4ApplyOp(aOp);
	}
}

//-----------------------------------------------------------------------

kSerializeRustClassP(cLuxProp_Button_SaveData, iLuxProp_SaveData)
kSerializeRustClassP(cLuxProp_Photocell_SaveData, iLuxProp_SaveData)
kSerializeRustClassP(cLuxProp_EmotionStone_SaveData, iLuxProp_SaveData)
kSerializeRustClassP(cLuxProp_OilBarrel_SaveData, iLuxProp_SaveData)
kSerializeRustClassP(cLuxProp_Lever_SaveData, iLuxProp_SaveData)
kSerializeRustClassP(cLuxProp_Wheel_SaveData, iLuxProp_SaveData)
kSerializeRustClassP(cLuxProp_MultiSlider_SaveData, iLuxProp_SaveData)
kSerializeRustClassP(cLuxProp_LevelDoor_SaveData, iLuxProp_SaveData)
kSerializeRustClassP(cLuxProp_Chest_SaveData, iLuxProp_SaveData)
kSerializeRustClassP(cLuxProp_MoveObject_SaveData, iLuxProp_SaveData)
kSerializeRustClassP(cLuxProp_Item_SaveData, iLuxProp_SaveData)
kSerializeRustClassP(cLuxProp_SwingDoor_SaveData, iLuxProp_SaveData)
kSerializeRustClassP(cLuxProp_Lamp_SaveData, iLuxProp_SaveData)

iLuxEntity_SaveData* cLuxPropRs::CreateSaveData()
{
	switch(GetPropType())
	{
	case eLuxPropType_Button: return hplNew(cLuxProp_Button_SaveData, ());
	case eLuxPropType_Photocell: return hplNew(cLuxProp_Photocell_SaveData, ());
	case eLuxPropType_EmotionStone: return hplNew(cLuxProp_EmotionStone_SaveData, ());
	case eLuxPropType_Lever: return hplNew(cLuxProp_Lever_SaveData, ());
	case eLuxPropType_Wheel: return hplNew(cLuxProp_Wheel_SaveData, ());
	case eLuxPropType_MultiSlider: return hplNew(cLuxProp_MultiSlider_SaveData, ());
	case eLuxPropType_LevelDoor: return hplNew(cLuxProp_LevelDoor_SaveData, ());
	case eLuxPropType_Item: return hplNew(cLuxProp_Item_SaveData, ());
	case eLuxPropType_Chest: return hplNew(cLuxProp_Chest_SaveData, ());
	case eLuxPropType_MoveObject: return hplNew(cLuxProp_MoveObject_SaveData, ());
	case eLuxPropType_SwingDoor: return hplNew(cLuxProp_SwingDoor_SaveData, ());
	case eLuxPropType_Lamp: return hplNew(cLuxProp_Lamp_SaveData, ());
	default: return hplNew(cLuxProp_OilBarrel_SaveData, ());
	}
}

void cLuxPropRs::SaveToSaveData(iLuxEntity_SaveData* apSaveData)
{
	super_class::SaveToSaveData(apSaveData);
	ohpl_prs_save(mpRs, apSaveData);
	if(GetPropType() == eLuxPropType_MultiSlider)
		static_cast<cLuxProp_MultiSlider_SaveData*>(apSaveData)->msChangeStateCallback = RsStr(kOhplPrsStrMultiCallback);
	if(GetPropType() == eLuxPropType_Chest)
	{
		cLuxProp_Chest_SaveData *pChest = static_cast<cLuxProp_Chest_SaveData*>(apSaveData);
		pChest->mbLocked = GetLocked();
		pChest->mlCoinsNeeded = ChestCoinsNeeded();
		return;
	}
	if(GetPropType() == eLuxPropType_LevelDoor)
	{
		cLuxProp_LevelDoor_SaveData *pDoor = static_cast<cLuxProp_LevelDoor_SaveData*>(apSaveData);
		pDoor->msTextEntry = RsStr(kOhplPrsDoorTextEntry);
		pDoor->msStartPos = RsStr(kOhplPrsDoorStartPos);
		pDoor->msMapFile = RsStr(kOhplPrsDoorMapFile);
		pDoor->msLockedSound = RsStr(kOhplPrsDoorLockedSound);
		pDoor->msLockedTextCat = RsStr(kOhplPrsDoorLockedCat);
		pDoor->msLockedTextEntry = RsStr(kOhplPrsDoorLockedEntry);
		return;
	}
	if(GetPropType() == eLuxPropType_Item)
	{
		cLuxProp_Item_SaveData *pItem = static_cast<cLuxProp_Item_SaveData*>(apSaveData);
		pItem->msVal = RsStr(kOhplPrsItemVal);
		pItem->msExtraVal = RsStr(kOhplPrsItemExtraVal);
		pItem->msSubItemTypeName = RsStr(kOhplPrsItemSubType);
		return;
	}
	if(GetPropType() == eLuxPropType_SwingDoor)
	{
		cLuxProp_SwingDoor_SaveData *pDoor = static_cast<cLuxProp_SwingDoor_SaveData*>(apSaveData);
		if(mpDamageMeshEntity[1]) pDoor->mDamageMesh1.FromMeshEntity(mpDamageMeshEntity[1]);
		if(mpDamageMeshEntity[2]) pDoor->mDamageMesh2.FromMeshEntity(mpDamageMeshEntity[2]);
		return;
	}
	if(GetPropType() == eLuxPropType_Lamp)
	{
		static_cast<cLuxProp_Lamp_SaveData*>(apSaveData)->msConnectionLight = RsStr(0);
		return;
	}
	if(GetPropType() != eLuxPropType_EmotionStone) return;
	cLuxProp_EmotionStone_SaveData *pData = static_cast<cLuxProp_EmotionStone_SaveData*>(apSaveData);
	pData->msDescCat = RsStr(kOhplPrsStrDescCat);
	pData->msDescEntry = RsStr(kOhplPrsStrDescEntry);
	pData->msTextCat = RsStr(kOhplPrsStrTextCat);
	pData->msTextEntry = RsStr(kOhplPrsStrTextEntry);
	pData->msSound = RsStr(kOhplPrsStrSound);
}

void cLuxPropRs::LoadFromSaveData(iLuxEntity_SaveData* apSaveData)
{
	super_class::LoadFromSaveData(apSaveData);
	if(GetPropType() == eLuxPropType_Chest)
	{
		cLuxProp_Chest_SaveData *pChest = static_cast<cLuxProp_Chest_SaveData*>(apSaveData);
		SetLocked(pChest->mbLocked, false);
		ohpl_prs_chest_coins(mpRs, true, pChest->mlCoinsNeeded);
		return;
	}
	if(GetPropType() == eLuxPropType_SwingDoor)
	{
		cLuxProp_SwingDoor_SaveData *pDoor = static_cast<cLuxProp_SwingDoor_SaveData*>(apSaveData);
		SetClosed(pDoor->mbClosed, false);
		ohpl_prs_load(mpRs, apSaveData, 0);
		if(mpDamageMeshEntity[1]) pDoor->mDamageMesh1.ToMeshEntity(mpDamageMeshEntity[1]);
		if(mpDamageMeshEntity[2]) pDoor->mDamageMesh2.ToMeshEntity(mpDamageMeshEntity[2]);
		return;
	}
	if(GetPropType() == eLuxPropType_Lamp)
	{
		ohpl_prs_load(mpRs, apSaveData, 0);
		const tString &sLight = static_cast<cLuxProp_Lamp_SaveData*>(apSaveData)->msConnectionLight;
		ohpl_prs_set_str(mpRs, 0, (const unsigned char*)sLight.data(), sLight.size());
		return;
	}
	int lStuck = ohpl_prs_load(mpRs, apSaveData, 0);
	if(IsJoint()) SetStuckState(lStuck, false);
	ohpl_prs_load(mpRs, apSaveData, 1);
	if(GetPropType() == eLuxPropType_MultiSlider)
	{
		const tString &sCallback = static_cast<cLuxProp_MultiSlider_SaveData*>(apSaveData)->msChangeStateCallback;
		SetChangeStateCallback(sCallback);
	}
	if(GetPropType() == eLuxPropType_LevelDoor)
	{
		cLuxProp_LevelDoor_SaveData *pDoor = static_cast<cLuxProp_LevelDoor_SaveData*>(apSaveData);
		const tString *vDoor[] = {NULL, NULL, &pDoor->msTextEntry, &pDoor->msMapFile, &pDoor->msStartPos, &pDoor->msLockedSound, &pDoor->msLockedTextCat, &pDoor->msLockedTextEntry};
		for(int i=2; i<8; ++i)
			ohpl_prs_set_str(mpRs, i, (const unsigned char*)vDoor[i]->data(), vDoor[i]->size());
		return;
	}
	if(GetPropType() == eLuxPropType_Item)
	{
		cLuxProp_Item_SaveData *pItem = static_cast<cLuxProp_Item_SaveData*>(apSaveData);
		const tString *vItem[] = {NULL, NULL, &pItem->msSubItemTypeName, &pItem->msVal, &pItem->msExtraVal};
		for(int i=2; i<5; ++i)
			ohpl_prs_set_str(mpRs, i, (const unsigned char*)vItem[i]->data(), vItem[i]->size());
		return;
	}
	if(GetPropType() != eLuxPropType_EmotionStone) return;
	cLuxProp_EmotionStone_SaveData *pData = static_cast<cLuxProp_EmotionStone_SaveData*>(apSaveData);
	const tString *vStr[] = {&pData->msDescCat, &pData->msDescEntry, &pData->msTextCat, &pData->msTextEntry, &pData->msSound};
	for(int i=0; i<5; ++i)
		ohpl_prs_set_str(mpRs, i, (const unsigned char*)vStr[i]->data(), vStr[i]->size());
}

//-----------------------------------------------------------------------
