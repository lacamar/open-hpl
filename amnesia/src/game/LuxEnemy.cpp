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

#include "LuxEnemy.h"

#include <cstring>

#include "LuxMap.h"
#include "LuxMapHelper.h"
#include "LuxMapHandler.h"
#include "LuxPlayer.h"
#include "LuxPlayerHelpers.h"
#include "LuxInteractConnections.h"
#include "LuxMusicHandler.h"
#include "LuxEffectHandler.h"
#include "LuxGlobalDataHandler.h"
#include "LuxEffectRenderer.h"
#include "LuxMoveState.h"
#include "LuxDebugHandler.h"
#include "LuxProgressLogHandler.h"
#include "LuxHelpFuncs.h"

#include "LuxProp.h"
#include "LuxProp_Object.h"

//////////////////////////////////////////////////////////////////////////
// Global Vars
//////////////////////////////////////////////////////////////////////////

//-----------------------------------------------------------------------

tWString gsLuxEnemyStates[] =
{
	_W("Idle"),
	_W("GoHome"),

	_W("Wait"),
	_W("Patrol"),
	_W("Investigate"),
	_W("Alert"),
	_W("Search"),
	_W("Eat"),

	_W("Hurt"),
	
	_W("Hunt"),
	_W("HuntPause"),
	_W("HuntWander"),
	
	_W("AttackMeleeShort"),
	_W("AttackMeleeLong"),
	_W("AttackRange"),
	_W("BreakDoor"),
	
	_W("Dead"),
	
	_W("NULL"), // End of pre-Pig states
	
	_W("Flee"),
	_W("Stalk"),
	_W("Track"),
	
	_W("NULL")
};

//-----------------------------------------------------------------------

static eLuxEnemyPoseType ToPoseType(const tString& asPose)
{
	tString sLowStr = cString::ToLowerCase(asPose);

	if(sLowStr == "biped") return eLuxEnemyPoseType_Biped;
	if(sLowStr == "quadruped") return eLuxEnemyPoseType_Quadruped;

	Error("Pose type '%s' does not exist! Using biped\n", asPose.c_str());
	return eLuxEnemyPoseType_Biped;
}

//-----------------------------------------------------------------------

struct cLuxEnemyLoadCall
{
	iLuxEnemyLoader *mpLoader;
	cWorld *mpWorld;
	iLuxEnemy *mpEnemy;
};

void iLuxEnemyLoader::LoadHost(void *apCall, uint32_t alOp, OhplAeLoadIo *apIo)
{
	cLuxEnemyLoadCall &c = *static_cast<cLuxEnemyLoadCall*>(apCall);
	iLuxEnemy *e = c.mpEnemy;
	OhplAeLoadIo &io = *apIo;
	tString sBytes = io.n ? tString((const char*)io.s, io.n) : tString();
	switch(alOp)
	{
	case kOhplAeLoad_Str:
	{
		tString *vSlots[] = {&e->msDangerMusic, &e->msMusic[eLuxEnemyMusic_Search], &e->msMusic[eLuxEnemyMusic_Attack],
			&e->msHitPS[0], &e->msHitPS[1], &e->msHitPS[2], &e->msHitPS[3], &e->msHitSound[0], &e->msHitSound[1], &e->msHitSound[2], &e->msHitSound[3],
			&e->msAmbientSound[eLuxEnemySoundState_Idle], &e->msAmbientSound[eLuxEnemySoundState_Alert], &e->msAmbientSound[eLuxEnemySoundState_Hunt],
			&e->mNormalAttackDamage.msHitSound, NULL, &e->mBreakDoorAttackDamage.msHitSound};
		*vSlots[io.i[0]] = sBytes;
		break;
	}
	case kOhplAeLoad_PreloadSound:
		gpBase->PreloadSound(sBytes);
		break;
	case kOhplAeLoad_PreloadPS:
		gpBase->PreloadParticleSystem(sBytes);
		break;
	case kOhplAeLoad_Error:
		Error("%s", sBytes.c_str());
		break;
	case kOhplAeLoad_CreateBody:
		io.p[0] = c.mpWorld->GetPhysicsWorld()->CreateCharacterBody(c.mpLoader->msName, cVector3f(io.f[0], io.f[1], io.f[2]));
		break;
	case kOhplAeLoad_PlaceBody:
	{
		iCharacterBody *pBody = static_cast<iCharacterBody*>(io.p[0]);
		pBody->SetFeetPosition(c.mpLoader->mpEntity->GetWorldPosition());
		e->mpCharBody = pBody;
		e->m_mtxCharMeshOffset = pBody->GetEntityOffset();
		break;
	}
	case kOhplAeLoad_Attack:
	{
		cEnemyAttackDamageData &d = io.i[0]==0 ? e->mNormalAttackDamage : e->mBreakDoorAttackDamage;
		d.mfMinDamage = io.f[0];
		d.mfMaxDamage = io.f[1];
		d.mfForce = io.f[2];
		d.mfMaxImpulse = io.f[3];
		d.mlStrength = io.i[1];
		d.mDamageType = (eLuxDamageType)io.i[2];
		break;
	}
	case kOhplAeLoad_AttackShape:
	{
		e->mNormalAttackSize.mvOffset = cVector3f(io.f[0], io.f[1], io.f[2]);
		cVector3f vSize(io.f[3], io.f[4], io.f[5]);
		e->mNormalAttackSize.mlShapeIdx = (int)e->mvAttackShapes.size();
		e->mvAttackShapes.push_back(c.mpWorld->GetPhysicsWorld()->CreateBoxShape(vSize, NULL));
		break;
	}
	}
}

//-----------------------------------------------------------------------

void iLuxEnemyLoader::AfterLoad(cXmlElement *apRootElem, const cMatrixf &a_mtxTransform,cWorld *apWorld, cResourceVarsObject *apInstanceVars)
{
	cLuxMap *pMap = gpBase->mpCurrentMapLoading;
	if(pMap==NULL) return;
	
	iLuxEnemy *pEnemy = hplNew(cLuxEnemyRs, (mpEntity->GetName(), mlID, pMap, mType));

	//////////////////////////////
	// Setup mesh entity
	mpEntity->Stop();
	//mpEntity->SetNormalizeAnimationWeights(false);

	//////////////////////////////
	// Set data
	pEnemy->mpWorld = apWorld;
	pEnemy->msFileName = msFileName;
	pEnemy->m_mtxOnLoadTransform = a_mtxTransform;
	pEnemy->mvOnLoadScale = mvScale;

	pEnemy->mpMeshEntity = mpEntity;

	pEnemy->mvLights = mvLights;
	pEnemy->mvParticleSystems = mvParticleSystems;
	pEnemy->mvBillboards = mvBillboards;
	pEnemy->mvBeams = mvBeams;
	
	cLuxEnemyLoadCall call = {this, apWorld, pEnemy};
	void *vObjs[5] = {pEnemy, &pEnemy->mCfg, &pEnemy->mA4, static_cast<iEntity3D*>(mpEntity), pEnemy->mpEn};
	ohpl_ae_after_load(LoadHost, &call, mpVarsRs, gpBase->mbHardMode, vObjs);

	//////////////////////////////
	// Extra setup

	pEnemy->SetupAfterLoad(apWorld);

	//Add to the current map
	pMap->AddEntity(pEnemy);

	pEnemy->SetActive(mbActive);

	///////////////////////////////
	// Instance vars
	if(apInstanceVars)
	{
		pEnemy->SetCallbackFunc(apInstanceVars->GetVarString("CallbackFunc", ""));
		pEnemy->mbDisableTriggers = apInstanceVars->GetVarBool("DisableTriggers", false);
		pEnemy->mA4.hallucination =  apInstanceVars->GetVarBool("Hallucination", false);
		pEnemy->mA4.hallucinationEndDist = apInstanceVars->GetVarFloat("HallucinationEndDist", false);
		pEnemy->mbBlind = apInstanceVars->GetVarBool("Blind", false);
		pEnemy->mbDeaf = apInstanceVars->GetVarBool("Deaf", false);

		pEnemy->mCurrentPose = ToPoseType(apInstanceVars->GetVarString("Pose", "biped"));

		pEnemy->Life(kOhplAeLife_InstanceVars, {{apInstanceVars->*(&iLuxEnemyLoader::mpVarsRs)}});
	}
}

//-----------------------------------------------------------------------

//-----------------------------------------------------------------------

//////////////////////////////////////////////////////////////////////////
// CONSTRUCTORS
//////////////////////////////////////////////////////////////////////////

//-----------------------------------------------------------------------

iLuxEnemy::iLuxEnemy(const tString &asName, int alID, cLuxMap *apMap, eLuxEnemyType aEnemyType) : iLuxEntity(asName,alID,apMap, eLuxEntityType_Enemy)
{
	mEnemyType = aEnemyType;

	mfInLanternLightCount =0;
	mNav = 0;
	mpNavDraw = NULL;
	mbDisableTriggers = false;
	mbDeaf = false;
	m_mtxCharMeshOffset = cMatrixf::Identity;
	memset(&mGa3Ctx, 0, sizeof(mGa3Ctx));
	mGa3Ctx.cur = reinterpret_cast<int*>(&mCurrentState);
	mGa3Ctx.next = reinterpret_cast<int*>(&mNextState);
	mGa3Ctx.prev = reinterpret_cast<int*>(&mPreviousState);
	mGa3Ctx.disabled = &mbDisabled;
	mGa3Ctx.lookCount = &mfLookForPlayerCount;
	mGa3Ctx.losCount = &mlPlayerInLOSCount;
	mGa3Ctx.canSee = &mbCanSeePlayer;
	mGa3Ctx.detected = &mbPlayerDetected;
	mGa3Ctx.inRange = &mbPlayerInRange;
	mGa3Ctx.checkDoorCount = &mfCheckAtDoorCount;
	mGa3Ctx.stuckAtDoor = &mbStuckAtDoor;
	mGa3Ctx.stuckDoorId = &mlStuckDoorID;
	mGa3Ctx.lastPosCount = &mfLastPlayerPosCount;
	mGa3Ctx.lastKnown = &mvLastKnownPlayerPos.x;
	mGa3Ctx.fovMul = &mfFOVMul;
	mGa3Ctx.sightRange = &mfSightRange;
	mGa3Ctx.health = &mfHealth;
	mGa3Ctx.blind = &mbBlind;
	mGa3Ctx.darknessSightRange = &mfDarknessSightRange;
	mGa3Ctx.inDarknessLightLevel = &mfPlayerInDarknessLightLevel;
	mGa3Ctx.crouchVisibleRangeMul = &mfCrouchVisibleRangeMul;
	mGa3Ctx.skipVisibilityHandicaps = &mbSkipVisibilityRangeHandicaps;
	mGa3Ctx.fov = &mfFOV;
	mGa3Ctx.fovXMul = &mfFOVXMul;
	mGa3Ctx.activationDistance = &mfActivationDistance;
	mGa3Ctx.maxRegenHealth = &mfMaxRegenHealth;
	mGa3Ctx.regenHealthSpeed = &mfRegenHealthSpeed;
	mGa3Ctx.damageCount = &mfDamageCount;
	mGa3Ctx.tempPos = &mvTempPos.x;
	mGa3Ctx.tempVal = &mfTempVal;
	mGa3Ctx.tempValL = &mlTempVal;
	mGa3Ctx.attackHitCounter = &mlAttackHitCounter;
	mGa3Ctx.forwardSpeed = &mfForwardSpeed;
	mGa3Ctx.backwardSpeed = &mfBackwardSpeed;
	mGa3Ctx.forwardAcc = &mfForwardAcc;
	mGa3Ctx.forwardDeacc = &mfForwardDeacc;
	mGa3Ctx.defForwardSpeed = &mfDefaultForwardSpeed;
	mGa3Ctx.defBackwardSpeed = &mfDefaultBackwardSpeed;
	mGa3Ctx.defForwardAcc = &mfDefaultForwardAcc;
	mGa3Ctx.defForwardDeacc = &mfDefaultForwardDeacc;
	mGa3Ctx.pose = reinterpret_cast<int*>(&mCurrentPose);
	mGa3Ctx.startPosition = &mvStartPosition.x;
	mGa3Ctx.hearVolume = &mfHearVolume;
	mGa3Ctx.playerSearchTime = &mfPlayerSearchTime;
	mGa3Ctx.normalAttackDistance = &mfNormalAttackDistance;
	mGa3Ctx.curPatrol = &mlCurrentPatrolNode;
	mGa3Ctx.isSeenByPlayer = &mbIsSeenByPlayer;
	mGa3Ctx.autoRemoveAtPathEnd = &mbAutoRemoveAtPathEnd;
	mGa3Ctx.cfg = &mCfg;
	OhplA4Io io = {};
	io.p[0] = &mGa3Ctx;
	io.p[1] = &mfInLanternLightCount;
	io.p[2] = &mbDisableTriggers;
	io.i[0] = aEnemyType;
	io.f[0] = gpBase->mpGameCfg->GetFloat("Enemy", "EnemyDarknessGlowMaxDistance",0);
	mpEn = reinterpret_cast<OhplEn1*>(Life(kOhplAeLife_New, io));

	mlMaxGroundCheckDists = 3;
	mbInWater = false;
	mfWaterSurfaceY = 0;
	mpWaterSurfaceData = NULL;
}

//-----------------------------------------------------------------------

iLuxEnemy::~iLuxEnemy()
{
	cWorld *pWorld = GetMap()->GetWorld();
	iPhysicsWorld *pPhysicsWorld = pWorld->GetPhysicsWorld();
	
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
	}

	////////////////////
	// Destroy attack shapes
	for(size_t i=0; i<mvAttackShapes.size();++i)
	{
		pPhysicsWorld->DestroyShape(mvAttackShapes[i]);
	}

	////////////////////
	// Physics
	if(mpCharBody)
	{
		pPhysicsWorld->DestroyCharacterBody(mpCharBody);
	}

	Life(kOhplAeLife_Free);
}

//-----------------------------------------------------------------------

//////////////////////////////////////////////////////////////////////////
// PUBLIC METHODS
//////////////////////////////////////////////////////////////////////////

//-----------------------------------------------------------------------

void iLuxEnemy::SetupAfterLoad(cWorld *apWorld)
{
	mNav = Life(kOhplAeLife_SetupAfterLoad);
	SetMoveSpeed(eLuxEnemyMoveSpeed_Walk);
}

//-----------------------------------------------------------------------

void iLuxEnemy::AfterWorldLoad()
{
	Life(kOhplAeLife_AfterWorldLoad);
}

//-----------------------------------------------------------------------

void iLuxEnemy::OnMapEnter()
{
	Life(kOhplAeLife_MapEnter);
}

//-----------------------------------------------------------------------

void iLuxEnemy::OnUpdate(float afTimeStep)
{
	OhplA4Host h = A4Host();
	ohpl_a4_on_update(&mA4,&h,afTimeStep);
	A4bDump();
}

//-----------------------------------------------------------------------

void iLuxEnemy::OnRenderSolid(cRendererCallbackFunctions* apFunctions)
{
	//return;
	iPhysicsWorld *pPhysicsWorld = GetMap()->GetPhysicsWorld();

	//pPhysicsWorld->RenderShapeDebugGeometry(mpCharBody->GetCurrentShape(), mpCharBody->GetMoveMatrix(), apFunctions->GetLowLevelGfx(),cColor(1,1));

	OhplA4Host host = A4Host();
	mpNavDraw = apFunctions;
	cVector3f vBodyPos = mpCharBody->GetPosition();
	ohpl_a4b_nav_render(mNav, &host, &vBodyPos.x);

	apFunctions->GetLowLevelGfx()->DrawSphere(mvLastKnownPlayerPos, 0.3f, cColor(1,0,0));


	////////////////////////////////////////
	// See max range
	cLuxPlayer *pPlayer = gpBase->mpPlayer;

	// Set up variables
	iCharacterBody *pPlayerBody = gpBase->mpPlayer->GetCharacterBody();
	float fDist = cMath::Vector3Dist(pPlayerBody->GetPosition(), mpCharBody->GetPosition());

	// Check if crouching
	bool bCrouching = false;
	if(pPlayer->GetCurrentMoveState() == eLuxMoveState_Normal)
	{
		cLuxMoveStateRs *pNormalMove = pPlayer->GetCurrentMoveStateData();
		if(pNormalMove->IsCrouching())
		{
			bCrouching = true;
		}
	}

	// Edit Range
	float fMaxRange = mfSightRange;

	if(pPlayer->GetHelperLightLevel()->GetNormalLightLevel() < mfPlayerInDarknessLightLevel && pPlayer->GetAvgSpeed() < 0.05f)
		fMaxRange = mfDarknessSightRange;

	if(bCrouching)
		fMaxRange = fMaxRange * mfCrouchVisibleRangeMul;

	apFunctions->GetLowLevelGfx()->DrawSphere(mpCharBody->GetPosition(), fMaxRange, cColor(0,1,1));

	Life(kOhplAeLife_RenderSolid);
}

//-----------------------------------------------------------------------

bool iLuxEnemy::CanInteract(iPhysicsBody *apBody)
{
	return false;
}

bool iLuxEnemy::OnInteract(iPhysicsBody *apBody, const cVector3f &avPos)
{
	return false;
}

//-----------------------------------------------------------------------

void iLuxEnemy::OnConnectionStateChange(iLuxEntity *apEntity, int alState)
{

}

//-----------------------------------------------------------------------

eLuxFocusCrosshair iLuxEnemy::GetFocusCrosshair(iPhysicsBody *apBody, const cVector3f &avPos)
{
	return eLuxFocusCrosshair_LastEnum;
}

//-----------------------------------------------------------------------

iEntity3D* iLuxEnemy::GetAttachEntity()
{
	return mpMeshEntity;
}

//-----------------------------------------------------------------------

void iLuxEnemy::GiveDamage(float afAmount, int alStrength)
{
	OhplA4Host h = A4Host();
	ohpl_a4_give_damage(&mA4,&h,afAmount,alStrength);
}

//-----------------------------------------------------------------------

void iLuxEnemy::ShowPlayerPosition()
{
	OhplA4Host h = A4Host();
	ohpl_a4_show_player_position(&mA4,&h);
}

void iLuxEnemy::AlertOfPlayerPresence()
{
	OhplA4Host h = A4Host();
	ohpl_a4_alert_of_player_presence(&mA4,&h);
}

//-----------------------------------------------------------------------

void iLuxEnemy::ChangeState(eLuxEnemyState aState)
{
	ohpl_a4_change_state(&mA4,(int)aState);
}

//-----------------------------------------------------------------------

void iLuxEnemy::SendMessage(eLuxEnemyMessage aType, float afTime, bool abLocalScope, const cVector3f& avX,float afX, int alX)
{
	OhplA4Host host = A4Host();
	ohpl_ga3_send_message(&mGa3Ctx, &host, aType, afTime, abLocalScope, &avX.x, afX, alX);
}

//-----------------------------------------------------------------------

void iLuxEnemy::PlayScriptedAnimation(const tString &asName, bool abLoop)
{
	PlayAnim(asName, abLoop, 0.5f);
}

//-----------------------------------------------------------------------

void iLuxEnemy::PlayAnim(	const tString &asName, bool abLoop, float afFadeTime,
							bool abDependsOnSpeed, float afSpeedMul,
							bool abSyncWithPrevFrame,
							bool abOverideMoveState,
							bool abUseMoveAnimWhenCurrentIsOver)
{
	OhplA4Host h = A4Host();
	ohpl_a4_play_anim(&mA4,&h,asName.c_str(),abLoop,afFadeTime,abDependsOnSpeed,afSpeedMul,abSyncWithPrevFrame,abOverideMoveState,abUseMoveAnimWhenCurrentIsOver);
}

//-----------------------------------------------------------------------

bool iLuxEnemy::PlayAnimImpl(	const tString &asName, bool abLoop, float afFadeTime,
								bool abDependsOnSpeed, float afSpeedMul,
								bool abSyncWithPrevFrame,
								bool abUseMoveAnimWhenCurrentIsOver)
{
	OhplA4Host h = A4Host();
	return ohpl_a4_play_anim_impl(&mA4,&h,asName.c_str(),abLoop,afFadeTime,abDependsOnSpeed,afSpeedMul,abSyncWithPrevFrame,abUseMoveAnimWhenCurrentIsOver);
}

//-----------------------------------------------------------------------

void iLuxEnemy::FadeOutCurrentAnim(float afFadeTime)
{
	OhplA4Host h = A4Host();
	ohpl_a4_fade_out_current_anim(&mA4,&h,afFadeTime);
}

//-----------------------------------------------------------------------

//-----------------------------------------------------------------------

cSoundEntity* iLuxEnemy::PlaySound(const tString &asName)
{
	if(asName=="") return NULL;

	cSoundEntity *pSound = GetMap()->GetWorld()->CreateSoundEntity("EnemySound", asName, true);
	if(pSound)
	{
		//pSound->SetPosition(mpCharBody->GetPosition());
		if(mpMeshEntity) mpMeshEntity->AddChild(pSound);
	}

	return pSound;
}

//-----------------------------------------------------------------------

//-----------------------------------------------------------------------

void iLuxEnemy::ResetProperties()
{
	OhplA4Host h = A4Host();
	ohpl_a4_reset_properties(&mA4,&h);
}

//-----------------------------------------------------------------------

void iLuxEnemy::FadeToSmoke(bool abPlaySound)
{
	///////////////////////////
	//Add particles at skeleton bones
	if(mpMeshEntity->GetMesh()->GetSkeleton())
	{
		cWorld *pWorld = GetMap()->GetWorld();
		for(int i=0; i<mpMeshEntity->GetBoneStateNum(); ++i)
		{
			cBoneState *pBone = mpMeshEntity->GetBoneState(i);

			//Check "size" of bone
			tString sPSFile = "ps_enemy_disappear_per_bone.ps";
			if(pBone->GetParent())
			{
				float fDist = cMath::Vector3Dist(pBone->GetLocalPosition(), pBone->GetParent()->GetLocalPosition());
				if(fDist < 0.1f) sPSFile = "ps_enemy_disappear_per_bone_small.ps";
			}

			cParticleSystem *pPS = pWorld->CreateParticleSystem("Disappear",sPSFile,0.3f);
			pPS->SetPosition(pBone->GetWorldPosition());
		}
	}

	///////////////////////////
	//Dissolve mesh
	if(mpMeshEntity->IsVisible())
		gpBase->mpMapHandler->GetCurrentMap()->AddDissolveEntity(mpMeshEntity, 1);
	SetActive(false);

	///////////////////////////
	//Play sound
	if(abPlaySound)
		gpBase->mpHelpFuncs->PlayGuiSoundData("enemy_hallucination_disappear", eSoundEntryType_Gui);
}

//-----------------------------------------------------------------------

void iLuxEnemy::AddPatrolNode(cAINode *apNode, float afWaitTime, const tString & asAnimation, bool abLoopAnimation)
{
	cLuxEnemyPatrolNode patrolNode;
	
	patrolNode.mfWaitTime = afWaitTime;
	patrolNode.mpNode = apNode;
	patrolNode.msAnimation = asAnimation;
	patrolNode.mbLoopAnimation = abLoopAnimation;

    mvPatrolNodes.push_back(patrolNode);
}

void iLuxEnemy::ClearPatrolNodes()
{
	mvPatrolNodes.clear();

	mlCurrentPatrolNode =0;
}

//-----------------------------------------------------------------------

//-----------------------------------------------------------------------

void iLuxEnemy::SetDisableTriggers(bool abX)
{
	mbDisableTriggers = abX;

	if(mbDisableTriggers)
	{
		Life(kOhplAeLife_DisableTriggers);
	}
}

//-----------------------------------------------------------------------

void iLuxEnemy::SetDisabled(bool abX)
{
	mbDisabled = abX;

	if(mbDisabled)
	{
		ohpl_a4b_nav_stop(mNav);
	}
}

//-----------------------------------------------------------------------

bool iLuxEnemy::InRangeOfFood(iPhysicsBody *apFoodBody)
{
	//TODO: Some general check here?
	return false;
}

//-----------------------------------------------------------------------

string& iLuxEnemy::GetCurrentEnemyStateName()
{
	msPolledEnemyStateName = cString::To8Char(gsLuxEnemyStates[mCurrentState]);
	return msPolledEnemyStateName;
}

//-----------------------------------------------------------------------

float iLuxEnemy::DrawDebug(cGuiSet *apSet,iFontData *apFont,float afStartY)
{
	if(mbDisabled) return afStartY;

	OhplA4Host host = A4Host();
	float fTowardAmount = 0;
	Life(kOhplAeLife_PlayerTowardAmount, {{&fTowardAmount}});

    apSet->DrawFont(apFont, cVector3f(5,afStartY,10),13,cColor(1,1), _W("Name: '%ls'"),cString::To16Char(GetName()).c_str());
	afStartY += 14;

	apSet->DrawFont(apFont, cVector3f(5,afStartY,10),13,cColor(1,1), 
		_W("  State: '%ls' PlayerSeen: %d PlayerDetected: %d PlayerInRange: %d StuckAtDoor: %d FOVMul: %f"),
		gsLuxEnemyStates[mCurrentState].c_str(), mbCanSeePlayer ? 1 : 0, mbPlayerDetected ? 1 : 0, mbPlayerInRange ? 1 : 0, mbStuckAtDoor ? 1 : 0,
		mfFOVMul);
	afStartY += 14;


	apSet->DrawFont(apFont, cVector3f(5,afStartY,10),13,cColor(1,1), 
		_W("  Health: %f FOVMul: %f DistFromStart: %f StuckCounter: %f Speed: %f SpeedPercent: %f Vel: %f"),
		mfHealth, mfFOVMul, cMath::Vector3Dist(mpCharBody->GetFeetPosition(), mvStartPosition), ohpl_a4b_mover_stuck(mNav), ohpl_ga3_mover_move_speed(&host), ohpl_ga3_mover_wanted_speed_amount(&host));
	afStartY += 14;

	apSet->DrawFont(apFont, cVector3f(5,afStartY,10),13,cColor(1,1), 
		_W("  DistToPlayer: %f PlayerDirAmount: %f CurrentPatrolNode: %d MoverSpeedMul: %f"), GetPlayerDistance(), fTowardAmount,
						mlCurrentPatrolNode, ohpl_ga3_mover_speed_mul(&mGa3Ctx, &host));
	afStartY += 14;

	//apSet->DrawFont(apFont, cVector3f(5,afStartY,10),13,cColor(1,1), 
	//	_W("  Climbing: %d"), mpCharBody->IsClimbing());
	//afStartY += 14;


	return afStartY;
}

//-----------------------------------------------------------------------

//////////////////////////////////////////////////////////////////////////
// PRIVATE METHODS
//////////////////////////////////////////////////////////////////////////

//-----------------------------------------------------------------------

void iLuxEnemy::UpdateAnimation(float afTimeStep)
{
	OhplA4Host h = A4Host();
	ohpl_a4_update_animation(&mA4,&h,afTimeStep);
}

//-----------------------------------------------------------------------

bool iLuxEnemy::TriggersDisabled()
{
	return mbDisableTriggers || gpBase->mpPlayer->GetHelperFlashback()->IsActive();
}

//-----------------------------------------------------------------------

bool iLuxEnemy::Attack(const cEnemyAttackSizeData &aSizeData, const cEnemyAttackDamageData &aDamageData, float afDamageMul)
{
	OhplA4Host h = A4Host();
	return ohpl_a4_attack(&mA4,&h,&aSizeData,&aDamageData,afDamageMul);
}

//-----------------------------------------------------------------------

void iLuxEnemy::SetMoveSpeed(eLuxEnemyMoveSpeed aType)
{
	ohpl_a4_set_move_speed(&mA4,(int)aType);
}

//-----------------------------------------------------------------------

cAINode *iLuxEnemy::GetSearchForPlayerNode(int alMaxIterations, float afMaxAngleMul, float afMinDistMul, float afMaxDistMul)
{
	OhplA4Host host = A4Host();
	const float vParams[4] = {mfPlayerSearchMaxAngle, mfPlayerSearchMinDistMul, mfPlayerSearchMaxDistMul, 0};
	int lIdx = ohpl_ga3_search_for_player_node(&mGa3Ctx, &host, alMaxIterations, afMaxAngleMul, afMinDistMul, afMaxDistMul, &vParams);
	return lIdx < 0 ? NULL : (cAINode*)ohpl_a4b_nav_cand(mNav, lIdx);
}

//-----------------------------------------------------------------------

cAINode *iLuxEnemy::GetPatrolAroundPlayerNode(int alMaxIterations, float afMaxAngleMul, float afMinDistMul, float afMaxDistMul)
{
	OhplA4Host host = A4Host();
	const float vParams[3] = {mfPlayerPatrolMaxAngle, mfPlayerPatrolMinDist, mfPlayerPatrolMaxDist};
	int lIdx = ohpl_ga3_patrol_around_player_node(&mGa3Ctx, &host, alMaxIterations, afMaxAngleMul, afMinDistMul, afMaxDistMul, &vParams, &mvStartPosition.x);
	return lIdx < 0 ? NULL : (cAINode*)ohpl_a4b_nav_cand(mNav, lIdx);
}

//-----------------------------------------------------------------------

static const cVector2f gvPosAdds[] = {cVector2f(0,0),
										cVector2f(0.75,0),
										cVector2f(-0.75,0),
										cVector2f(0,1),
										cVector2f(0,-1),
										cVector2f(0.5,0.5),
										cVector2f(-0.5,0.5),
										cVector2f(0.25,0),
										cVector2f(-0.25,0)
};

bool iLuxEnemy::LineOfSight(const cVector3f &avPos, const cVector3f &avSize, bool abCheckFOV)
{
	OhplA4Host host = A4Host();
	return ohpl_ga3_line_of_sight(&mGa3Ctx, &host, &avPos.x, &avSize.x, abCheckFOV, NULL);
}

bool iLuxEnemy::LineOfSight(const cVector3f &avPos, const cVector3f &avSize, bool abCheckFOV, const cVector3f& avSourcePos)
{
	OhplA4Host host = A4Host();
	return ohpl_ga3_line_of_sight(&mGa3Ctx, &host, &avPos.x, &avSize.x, abCheckFOV, &avSourcePos.x);
}

//////////////////////////////////////////////////////////////////////////
// SAVE DATA STUFF
//////////////////////////////////////////////////////////////////////////

//-----------------------------------------------------------------------
kSerializeRustClass(cLuxStateMessage_SaveData)

//-----------------------------------------------------------------------

kSerializeRustClass(cLuxEnemyPatrolNode_SaveData)

//-----------------------------------------------------------------------

kSerializeRustClassV(iLuxEnemy_SaveData, iLuxEntity_SaveData)

//-----------------------------------------------------------------------

kSerializeRustClass(cLuxEnemyMover_SaveData)

//-----------------------------------------------------------------------

kSerializeRustClass(cLuxEnemyPathfinder_SaveData)

//-----------------------------------------------------------------------

iLuxEntity* iLuxEnemy_SaveData::CreateEntity(cLuxMap *apMap)
{
	cWorld *pWorld = apMap->GetWorld();
	apMap->ResetLatestEntity();
	pWorld->CreateEntity(msName,m_mtxOnLoadTransform, msFileName, mlID, true, mvOnLoadScale);

	return apMap->GetLatestEntity();
}

//-----------------------------------------------------------------------

void iLuxEnemy::SaveOp(uint32_t alOp, iLuxEntity_SaveData *apData)
{
	OhplAeSave save = {static_cast<iLuxEnemy_SaveData*>(apData), msFileName.c_str(), &m_mtxOnLoadTransform.m[0][0], &mvOnLoadScale.x, &mbDisableTriggers, &mbDeaf};
	Life(alOp, {{&save}});
}

void iLuxEnemy::SaveToSaveData(iLuxEntity_SaveData* apSaveData)
{
	super_class::SaveToSaveData(apSaveData);
	SaveOp(kOhplAeLife_Save, apSaveData);
}

//-----------------------------------------------------------------------

void OhplA4bOnLoad();

void iLuxEnemy::LoadFromSaveData(iLuxEntity_SaveData* apSaveData)
{
	OhplA4bOnLoad();
	super_class::LoadFromSaveData(apSaveData);
	SaveOp(kOhplAeLife_Load, apSaveData);
}

//-----------------------------------------------------------------------

void iLuxEnemy::SetupSaveData(iLuxEntity_SaveData *apSaveData)
{
	super_class::SetupSaveData(apSaveData);
	Life(kOhplAeLife_SetupSave, {{static_cast<iLuxEnemy_SaveData*>(apSaveData)}});
}

//-----------------------------------------------------------------------

kSerializeRustClassP(cLuxEnemy_Grunt_SaveData, iLuxEnemy_SaveData)
kSerializeRustClassP(cLuxEnemy_WaterLurker_SaveData, iLuxEnemy_SaveData)
kSerializeRustClassP(cLuxEnemy_ManPig_SaveData, iLuxEnemy_SaveData)
