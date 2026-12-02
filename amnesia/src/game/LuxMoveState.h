#ifndef LUX_MOVE_STATE_H
#define LUX_MOVE_STATE_H

#include "LuxBase.h"
#include "LuxTypes.h"
#include "RustLuxPlayerA3.h"

class cLuxPlayer;
class cLuxMoveStateRs;

class cLuxMoveStateCallback : public iCharacterBodyCallback
{
public:
	cLuxMoveStateCallback(cLuxMoveStateRs *apMoveState) : mpMoveState(apMoveState) {}
	virtual ~cLuxMoveStateCallback();

	void OnGravityCollide(iCharacterBody *apCharBody, iPhysicsBody *apBody, cCollideData *apCollideData);
	void OnHitGround(iCharacterBody *apCharBody, const cVector3f &avVel){}

private:
	cLuxMoveStateRs *mpMoveState;
};

class cLuxMoveStateRs
{
friend class cLuxMoveStateCallback;
public:
	cLuxMoveStateRs(cLuxPlayer *apPlayer, eLuxMoveState aKind);
	~cLuxMoveStateRs();

	void OnMapEnter();
	void OnEnterState(eLuxMoveState aPrevState);
	void OnLeaveState(eLuxMoveState aNewState);
	void Update(float afTimeStep);

	bool GetAllowsInteraction();
	bool OnMove(eCharDir aDir, float afMul);
	bool OnAddYaw(float afAmount);
	bool OnAddPitch(float afAmount);

	void OnRun(bool abActive);
	void OnCrouch(bool abActive);
	void OnJump(bool abActive);
	void OnDraw(float afFrameTime){}

	void OnGravityCollide(iCharacterBody *apCharBody, float afNormalY);
	void Jump();
	void SetCrouch(bool abActive);
	void ResetJumping();

	bool IsRunning();
	bool IsCrouching();
	void RestoreCrouching(bool abActive);
	float GetHeadBobCount();
	float GetMoveSpeedMul();
	float GetRunSpeedMul();

private:
	static int32_t HostCall(void *apCtx, uint32_t alOp, OhplA3Io *apIo);
	OhplA3Host MakeHost() { OhplA3Host h = {this, HostCall}; return h; }
	size_t Body();

	cLuxPlayer *mpPlayer;
	OhplMoveRs *mpRs;
	cLuxMoveStateCallback mCallback;
	tString msScratch;
};

#endif
